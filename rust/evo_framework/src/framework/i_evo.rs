///IEvo
pub trait IEvo {
    ///evo_version
    fn evo_version() -> u64{
        crate::VERSION
    }
    ///version
    fn version(&self) -> u64{
        Self::evo_version()
    }

}