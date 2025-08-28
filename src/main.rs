use bevy::prelude::*;
use bevy_gauge::prelude::*;

// TODO: Can I get these as integers?
stat_component!(
    pub struct Health {
        max: f32 <- "Life",
        current: f32 -> $
    }
);

impl WriteBack for Health {
    fn write_back(&self, target_entity: Entity, stats_mutator: &mut StatsMutator) {
        let _ = stats_mutator.set(target_entity, "$[Health.current]", self.current);
    }
}

fn main() {
    println!("Hello World!")
}