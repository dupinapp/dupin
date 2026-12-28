#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub const MAX_LINE_BYTES: usize = 8 * 1024;

#[derive(Default)]
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub struct LineDecoder {
    pub(crate) line: Vec<u8>,
    pub(crate) truncated: bool,
    carriage_return: bool,
}

impl LineDecoder {
    #[cfg_attr(verus_keep_ghost, verus_spec(finish =>
        requires old(self).line@.len() <= MAX_LINE_BYTES,
        ensures
            finish == (byte == b'\r' || (byte == b'\n' && !old(self).carriage_return)),
            final(self).carriage_return == (byte == b'\r'),
            final(self).line@.len() <= MAX_LINE_BYTES,
            final(self).line@ == if byte != b'\r' && byte != b'\n' && old(self).line@.len() < MAX_LINE_BYTES {
                old(self).line@.push(byte)
            } else {
                old(self).line@
            },
            final(self).truncated == (old(self).truncated ||
                (byte != b'\r' && byte != b'\n' && old(self).line@.len() == MAX_LINE_BYTES)),
    ))]
    pub(crate) fn push_byte(&mut self, byte: u8) -> bool {
        let after_cr = self.carriage_return;
        self.carriage_return = byte == b'\r';
        match byte {
            b'\r' => true,
            b'\n' => !after_cr,
            _ => {
                if self.line.len() < MAX_LINE_BYTES {
                    self.line.push(byte);
                } else {
                    self.truncated = true;
                }
                false
            }
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures
            final(self).line@.len() == 0,
            !final(self).truncated,
            final(self).carriage_return == old(self).carriage_return,
    ))]
    pub(crate) fn clear_line(&mut self) {
        self.line.clear();
        self.truncated = false;
    }
}

#[cfg(verus_keep_ghost)]
verus! {
    fn split_crlf_ends_one_line(mut decoder: LineDecoder)
        requires decoder.line@.len() <= MAX_LINE_BYTES,
    {
        let cr = decoder.push_byte(b'\r');
        assert(cr);
        decoder.clear_line();
        let lf = decoder.push_byte(b'\n');
        assert(!lf && decoder.line@.len() == 0 && !decoder.truncated);
        let next = decoder.push_byte(b'\n');
        assert(next);
    }
}
