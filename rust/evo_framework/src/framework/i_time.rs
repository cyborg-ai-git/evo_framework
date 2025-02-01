
pub trait ITime{
    fn time(&self) -> u64;
    fn set_time(&mut self, time: u64);
}