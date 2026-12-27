//! A resting TeX as bytes: to come back to, or for the next process to go on from.

use crate::host::Word;
use crate::tex::{InStateRecord, ListStateRecord};

/// Something that can be put into bytes, and filled from them where it is. Tables are
/// copied as they lie in memory: this is for the same program on the same machine.
/// A table may be filled in part; what is beyond was not in use.
pub trait Frozen {
    fn put(&self, out: &mut Vec<u8>);
    fn take_from(&mut self, from: &mut &[u8]) -> Option<()>;
}

pub fn put_block(bytes: &[u8], out: &mut Vec<u8>) {
    out.extend((bytes.len() as u64).to_le_bytes());
    out.extend(bytes);
}

pub fn get_block<'a>(from: &mut &'a [u8]) -> Option<&'a [u8]> {
    let (length, rest) = from.split_at_checked(8)?;
    let length = usize::try_from(u64::from_le_bytes(length.try_into().ok()?)).ok()?;
    let (block, rest) = rest.split_at_checked(length)?;
    *from = rest;
    Some(block)
}

pub fn skip(from: &mut &[u8]) -> Option<()> {
    get_block(from).map(drop)
}

macro_rules! as_they_are {
    ($($kind:ty)*) => {$(
        impl Frozen for $kind {
            fn put(&self, out: &mut Vec<u8>) {
                put_block(bytemuck::bytes_of(self), out);
            }
            fn take_from(&mut self, from: &mut &[u8]) -> Option<()> {
                *self = bytemuck::try_pod_read_unaligned(get_block(from)?).ok()?;
                Some(())
            }
        }
        impl Frozen for [$kind] {
            fn put(&self, out: &mut Vec<u8>) {
                put_block(bytemuck::cast_slice(self), out);
            }
            fn take_from(&mut self, from: &mut &[u8]) -> Option<()> {
                let block = get_block(from)?;
                bytemuck::cast_slice_mut::<_, u8>(self).get_mut(..block.len())?.copy_from_slice(block);
                Some(())
            }
        }
    )*};
}

as_they_are!(u8 i32 f64 Word ListStateRecord InStateRecord);

impl Frozen for bool {
    fn put(&self, out: &mut Vec<u8>) {
        u8::from(*self).put(out);
    }
    fn take_from(&mut self, from: &mut &[u8]) -> Option<()> {
        *self = get_block(from)? != [0];
        Some(())
    }
}

impl Frozen for [bool] {
    fn put(&self, out: &mut Vec<u8>) {
        put_block(bytemuck::cast_slice(self), out);
    }
    fn take_from(&mut self, from: &mut &[u8]) -> Option<()> {
        let block = get_block(from)?;
        self.get_mut(..block.len())?.iter_mut().zip(block).for_each(|(to, &from)| *to = from != 0);
        Some(())
    }
}
