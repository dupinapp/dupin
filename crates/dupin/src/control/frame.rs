#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub const MAX_FRAME: usize = 512 * 1024;

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures
        result.is_some() == (size <= MAX_FRAME),
        result.is_some() ==> result.unwrap() == size,
))]
pub(crate) fn payload_len(size: u32) -> Option<usize> {
    if size > MAX_FRAME as u32 {
        None
    } else {
        Some(size as usize)
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures
        result.is_some() == (size <= MAX_FRAME),
        result.is_some() ==> result.unwrap() == size,
))]
pub(crate) fn wire_len(size: usize) -> Option<u32> {
    if size > MAX_FRAME { None } else { Some(size as u32) }
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures
        result == (old(buffer)@.len() + bytes@.len() <= MAX_FRAME),
        result ==> final(buffer)@ == old(buffer)@ + bytes@,
        result ==> final(buffer)@.len() <= MAX_FRAME,
        result ==> final(buffer)@.len() <= u32::MAX,
        !result ==> final(buffer)@ == old(buffer)@,
))]
pub(crate) fn append(buffer: &mut Vec<u8>, bytes: &[u8]) -> bool {
    if buffer.len().saturating_add(bytes.len()) > MAX_FRAME {
        return false;
    }
    buffer.extend_from_slice(bytes);
    true
}

#[cfg(verus_keep_ghost)]
verus! {
    fn accepted_length_round_trips(mut buffer: Vec<u8>, bytes: &[u8]) {
        let before = buffer.len();
        if append(&mut buffer, bytes) {
            let size = wire_len(buffer.len()).unwrap();
            let read = payload_len(size).unwrap();
            assert(read == before + bytes.len());
        }
    }
}
