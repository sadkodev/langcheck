//! End-to-end L0–L3 benchmark for a median sentence.
//!
//! The PRD target is a median of less than 10 ms per average sentence; this
//! bench makes regressions visible in CI
//! (`cargo bench -p langcheck-langs -- --test`).

use criterion::{black_box, criterion_group, criterion_main, Criterion};

use langcheck_langs::{all_rules, registry};
use langcore::{LanguageId, RuleSet};

const EN_SENTENCE: &str =
    "The quick brown fox jumps over the lazy dog and the car blue was parked nearby.";
const FR_SENTENCE: &str =
    "Le renard brun rapide saute par-dessus le chien paresseux et la voiture bleue est garée.";
const ES_SENTENCE: &str =
    "El rápido zorro marrón salta sobre el perro perezoso y el coche azul está aparcado.";

fn check(c: &mut Criterion, language: LanguageId, text: &str) {
    let packs = registry();
    let rules: RuleSet = all_rules();
    c.bench_function(&format!("pipeline_l0_l3_{}", language.code()), |b| {
        b.iter(|| {
            let document = packs
                .get(language)
                .map(|pack| pack.document(black_box(text)))
                .expect("pack is registered");
            rules.check(&document)
        })
    });
}

fn pipeline(c: &mut Criterion) {
    check(c, LanguageId::EN, EN_SENTENCE);
    check(c, LanguageId::FR, FR_SENTENCE);
    check(c, LanguageId::ES, ES_SENTENCE);

    let detector = langcheck_langs::detector().expect("detection enabled");
    c.bench_function("detect_language_en", |b| {
        b.iter(|| detector.detect(black_box(EN_SENTENCE)))
    });
}

criterion_group!(benches, pipeline);
criterion_main!(benches);
