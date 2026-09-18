mod model;
mod extract {
    pub struct Analysis {
        pub snapshot: crate::model::Snapshot,
        pub source_root: std::path::PathBuf,
    }
}
mod semantic;

fn main() -> anyhow::Result<()> {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixture");
    let analysis = semantic::analyze(&fixture, &Default::default())?;
    let snapshot = analysis.snapshot;
    anyhow::ensure!(snapshot.limitations.is_empty(), "coverage gaps: {:?}", snapshot.limitations);
    anyhow::ensure!(snapshot.uses.iter().all(|usage| usage.to.is_some()), "unresolved observations remain");
    anyhow::ensure!(snapshot.analysis.as_ref().unwrap()["complete"] == true, "collector did not mark complete");
    let holder = snapshot.elements.values().find(|item| item.name == "Holder").unwrap();
    let leaf = snapshot.elements.values().find(|item| item.name == "Leaf").unwrap();
    let derived_call = snapshot.uses.iter().find(|usage| {
        usage.from == holder.id && usage.to.as_deref() == Some(&leaf.id)
            && usage.spelling == "leaf.clone()" && usage.resolution == "semantic"
            && usage.target_member.as_ref().is_some_and(|id| snapshot.elements[id].name == "clone")
    }).ok_or_else(|| anyhow::anyhow!("collector lost the derived Holder → Leaf::clone relationship"))?;
    eprintln!("Verified derived call: {} → {}; target member {}; source precision {}", derived_call.spelling, leaf.name, derived_call.target_member.as_ref().unwrap(), derived_call.source_precision.as_ref().unwrap());
    println!("{}",serde_json::to_string_pretty(&serde_json::json!({"snapshot": snapshot}))?);
    Ok(())
}
