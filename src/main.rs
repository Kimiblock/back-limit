#[derive(Debug, thiserror::Error)]
pub enum MainError {}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), MainError> {
	unimplemented!()
}
