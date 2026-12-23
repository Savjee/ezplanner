use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Embedding {
    /// The sites that may show the planner in an iframe, such as
    /// `FRAME_ANCESTORS=https://ha.example.com,http://192.168.1.10:8123`.
    #[env("FRAME_ANCESTORS", separator = ",")]
    pub frame_ancestors: Vec<String>,
}
