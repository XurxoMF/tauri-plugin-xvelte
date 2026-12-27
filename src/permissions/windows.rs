//! Windows implementation for changing a single SID’s explicit access in a DACL.
//! A DACL is the list of access rules attached to a file or directory. An ACE is one entry in that list.

use std::{
    ffi::{OsString, c_void},
    fs::{File, OpenOptions},
    io,
    os::windows::{ffi::OsStringExt, fs::OpenOptionsExt, io::AsRawHandle},
    path::{Path, PathBuf},
    ptr::null_mut,
};

use windows_sys::Win32::{
    Foundation::{ERROR_SUCCESS, HANDLE, LocalFree},
    Security::{
        ACCESS_ALLOWED_ACE, ACE_HEADER, ACL, ACL_REVISION_DS, ACL_SIZE_INFORMATION,
        AclSizeInformation, AddAccessAllowedAceEx, AddAce,
        Authorization::{ConvertStringSidToSidW, GetSecurityInfo, SE_FILE_OBJECT, SetSecurityInfo},
        DACL_SECURITY_INFORMATION, EqualSid, GetAce, GetAclInformation, GetLengthSid,
        INHERITED_ACE, InitializeAcl, NO_INHERITANCE, PSID,
    },
    Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT,
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_GENERIC_EXECUTE,
        FILE_GENERIC_READ, FILE_GENERIC_WRITE, FILE_READ_ATTRIBUTES, GetFileInformationByHandle,
        GetFinalPathNameByHandleW, READ_CONTROL, VOLUME_NAME_DOS, WRITE_DAC,
    },
};

use crate::{Error, Result, WindowsAccess};

/// Updates one SID’s explicit allow entry on the requested filesystem object.
pub(super) fn set_acl(path: &Path, sid: &str, rights: &[WindowsAccess]) -> Result<()> {
    let sid = parse_sid(sid)?;
    let file = open_target(path)?;
    let handle = file.as_raw_handle();
    let (descriptor, old_acl) = read_dacl(handle)?;
    // Windows expects one bitmask for the selected read, write and execute rights.
    let mask = rights.iter().fold(0, |mask, right| {
        mask | match right {
            WindowsAccess::Read => FILE_GENERIC_READ,
            WindowsAccess::Write => FILE_GENERIC_WRITE,
            WindowsAccess::Execute => FILE_GENERIC_EXECUTE,
        }
    });
    let mut new_acl = replace_explicit_allow(old_acl, sid.0, mask)?;
    // SAFETY: The file handle has WRITE_DAC and new_acl is a live non-null ACL.
    let status = unsafe {
        SetSecurityInfo(
            handle,
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            new_acl.as_mut_ptr().cast(),
            null_mut(),
        )
    };
    drop(descriptor);
    win_result(status)
}

const ACCESS_ALLOWED_ACE_TYPE: u8 = 0;

/// Builds a replacement DACL with the explicit allow entry for the selected SID updated.
// Preserve deny, object-specific, inherited, and other principals' ACEs in their original order.
fn replace_explicit_allow(old: *const ACL, sid: PSID, mask: u32) -> Result<Vec<u32>> {
    let mut info = ACL_SIZE_INFORMATION::default();
    // SAFETY: old points into the live security descriptor; info is a correctly sized output.
    bool_result(unsafe {
        GetAclInformation(
            old,
            (&raw mut info).cast(),
            size_of::<ACL_SIZE_INFORMATION>() as u32,
            AclSizeInformation,
        )
    })?;
    // SAFETY: sid is a validated SID returned by ConvertStringSidToSidW.
    let sid_size = unsafe { GetLengthSid(sid) } as usize;
    let added = if mask == 0 {
        0
    } else {
        size_of::<ACCESS_ALLOWED_ACE>() - size_of::<u32>() + sid_size
    };
    let bytes = info.AclBytesInUse as usize + added;
    let mut storage = vec![0u32; bytes.div_ceil(size_of::<u32>())];
    let capacity = u16::try_from(storage.len() * size_of::<u32>())
        .map_err(|_| Error::InvalidInput("The resulting Windows ACL is too large"))?;
    let acl: *mut ACL = storage.as_mut_ptr().cast();
    // SAFETY: Storage is DWORD-aligned and remains allocated for all writes to acl.
    bool_result(unsafe { InitializeAcl(acl, u32::from(capacity), ACL_REVISION_DS) })?;
    let mut pending = mask != 0;

    for index in 0..info.AceCount {
        let mut raw = null_mut();
        // SAFETY: index is within old's ACE count and raw is writable.
        bool_result(unsafe { GetAce(old, index, &mut raw) })?;
        // SAFETY: GetAce returned a pointer to a validated ACE header in old.
        let header = unsafe { &*raw.cast::<ACE_HEADER>() };
        let inherited = u32::from(header.AceFlags) & INHERITED_ACE != 0;
        // Insert the explicit entry before inherited entries. An empty rights list inserts nothing.
        if pending && inherited {
            add_allow(acl, sid, mask)?;
            pending = false;
        }
        if !inherited && header.AceType == ACCESS_ALLOWED_ACE_TYPE {
            // SAFETY: ACE type identifies the layout containing SidStart.
            let ace = unsafe { &*raw.cast::<ACCESS_ALLOWED_ACE>() };
            // SAFETY: SidStart begins an inline SID inside the original ACE.
            if unsafe { EqualSid((&raw const ace.SidStart).cast_mut().cast(), sid) } != 0 {
                continue;
            }
        }
        // SAFETY: raw points to the original ACE and AceSize includes its full contents.
        bool_result(unsafe { AddAce(acl, ACL_REVISION_DS, u32::MAX, raw, header.AceSize.into()) })?;
    }
    if pending {
        add_allow(acl, sid, mask)?;
    }
    Ok(storage)
}

/// Appends an allow entry for the target object with inheritance disabled.
fn add_allow(acl: *mut ACL, sid: PSID, mask: u32) -> Result<()> {
    // SAFETY: Both pointers are valid for the duration of this call.
    bool_result(unsafe { AddAccessAllowedAceEx(acl, ACL_REVISION_DS, NO_INHERITANCE, mask, sid) })
}

/// Converts a failed Win32 BOOL return value to its operating-system error.
fn bool_result(success: i32) -> Result<()> {
    if success == 0 {
        return Err(io::Error::last_os_error().into());
    }
    Ok(())
}

/// Owns memory returned by Win32 APIs that must be freed with LocalFree.
struct LocalAllocation(*mut c_void);

impl Drop for LocalAllocation {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: This allocation was returned by Win32 and must be released with LocalFree.
            unsafe { LocalFree(self.0) };
        }
    }
}

/// Converts the frontend’s textual Windows security identifier to a native SID.
fn parse_sid(sid: &str) -> Result<LocalAllocation> {
    if sid.contains('\0') || !sid.starts_with("S-") {
        return Err(Error::InvalidInput(
            "Expected a Windows security identifier (SID)",
        ));
    }
    let sid: Vec<u16> = sid.encode_utf16().chain([0]).collect();
    let mut parsed = null_mut();
    // SAFETY: sid is NUL-terminated and parsed is a writable out pointer.
    let success = unsafe { ConvertStringSidToSidW(sid.as_ptr(), &mut parsed) };
    let parsed = LocalAllocation(parsed);
    if success == 0 {
        return Err(Error::InvalidInput(
            "Invalid Windows security identifier (SID)",
        ));
    }
    Ok(parsed)
}

/// Returns the existing DACL and the security descriptor that owns its memory.
fn read_dacl(handle: HANDLE) -> Result<(LocalAllocation, *mut ACL)> {
    let mut descriptor = null_mut();
    let mut acl = null_mut();
    // SAFETY: handle is live and both requested outputs have writable storage.
    let status = unsafe {
        GetSecurityInfo(
            handle,
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut acl,
            null_mut(),
            &mut descriptor,
        )
    };
    let descriptor = LocalAllocation(descriptor);
    win_result(status)?;
    if acl.is_null() {
        return Err(Error::InvalidInput(
            "The target has no explicit Windows DACL to edit",
        ));
    }
    Ok((descriptor, acl))
}

/// Opens the target for editing its DACL and verifies the identity of the opened path.
fn open_target(path: &Path) -> Result<File> {
    let file = OpenOptions::new()
        .access_mode(READ_CONTROL | WRITE_DAC | FILE_READ_ATTRIBUTES)
        // Exclusive access also prevents SetSecurityInfo from propagating ACEs to children.
        .share_mode(0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let handle = file.as_raw_handle();
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: handle is live and info is writable.
    if unsafe { GetFileInformationByHandle(handle, &mut info) } == 0 {
        return Err(io::Error::last_os_error().into());
    }
    if info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || (info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY == 0 && info.nNumberOfLinks != 1)
        || final_path(handle)? != path
    {
        return Err(Error::InvalidPath);
    }
    Ok(file)
}

/// Reads the path from the open handle so it can be checked against the authorized path.
fn final_path(handle: HANDLE) -> Result<PathBuf> {
    // SAFETY: handle is live. A null buffer of size zero queries the required allocation.
    let size = unsafe { GetFinalPathNameByHandleW(handle, null_mut(), 0, VOLUME_NAME_DOS) };
    if size == 0 {
        return Err(io::Error::last_os_error().into());
    }
    let mut buffer = vec![0u16; size as usize];
    // SAFETY: buffer has space for size UTF-16 code units.
    let size =
        unsafe { GetFinalPathNameByHandleW(handle, buffer.as_mut_ptr(), size, VOLUME_NAME_DOS) };
    if size == 0 {
        return Err(io::Error::last_os_error().into());
    }
    if size as usize >= buffer.len() {
        return Err(Error::InvalidPath);
    }
    Ok(PathBuf::from(OsString::from_wide(&buffer[..size as usize])))
}

/// Converts a direct Win32 status code to the plugin’s result type.
fn win_result(status: u32) -> Result<()> {
    if status != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(status as i32).into());
    }
    Ok(())
}

// Windows-only unit tests inspect the resulting ACL on temporary files and directories.
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn explicit_access(path: &Path, sid: &str) -> Option<u32> {
        let sid = parse_sid(sid).unwrap();
        let file = open_target(path).unwrap();
        let (_descriptor, acl) = read_dacl(file.as_raw_handle()).unwrap();
        // SAFETY: acl is a valid ACL owned by the live descriptor.
        for index in 0..unsafe { (*acl).AceCount } {
            let mut raw = null_mut();
            // SAFETY: index is within the ACL and raw is writable.
            assert_ne!(unsafe { GetAce(acl, u32::from(index), &mut raw) }, 0);
            let ace = raw.cast::<ACCESS_ALLOWED_ACE>();
            // SAFETY: All ACEs start with a header. Only read the SID after validating the type.
            if unsafe {
                (*ace).Header.AceType == ACCESS_ALLOWED_ACE_TYPE
                    && EqualSid((&raw const (*ace).SidStart).cast_mut().cast(), sid.0) != 0
            } {
                return Some(unsafe { (*ace).Mask });
            }
        }
        None
    }

    #[test]
    fn changes_and_removes_access_on_a_file_and_directory() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().canonicalize().unwrap().join("directory");
        fs::create_dir(&directory).unwrap();
        let file = directory.join("file");
        fs::write(&file, b"preserved").unwrap();
        let sid = "S-1-5-21-1-2-3-12345";

        for path in [&directory, &file] {
            set_acl(path, sid, &[WindowsAccess::Read]).unwrap();
            assert_eq!(explicit_access(path, sid), Some(FILE_GENERIC_READ));
            set_acl(path, sid, &[]).unwrap();
            assert_eq!(explicit_access(path, sid), None);
        }
        assert_eq!(fs::read(&file).unwrap(), b"preserved");
    }
}
