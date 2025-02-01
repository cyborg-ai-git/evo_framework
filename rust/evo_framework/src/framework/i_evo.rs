
pub trait IEvo {
    fn evo_version() -> u64{
        crate::VERSION
    }
    fn version(&self) -> u64{
        Self::evo_version()
    }

}