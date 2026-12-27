/// Each machine has its own construction function and component definitions.
pub mod machines {
    pub mod fls_364_v1;
    pub mod hefie2;
    pub mod linear_spm;
}

pub mod persistence;

#[cfg(feature = "plot")]
pub mod visualization;
