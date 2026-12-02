use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Planner {
    /// The columns shown for every day, such as `SECTIONS=Wij,Lewis,Vince`.
    #[env("SECTIONS", separator = ",")]
    pub sections: Vec<String>,

    /// How many days ahead the planner shows, after today.
    #[env("PLANNER_DAYS", default = 20)]
    pub days: i64,
}
