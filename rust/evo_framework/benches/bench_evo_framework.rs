//==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
//==================================================================================================
use std::hint::black_box;
use criterion::{ criterion_group, criterion_main, Criterion};
use evo_framework::{IEvo, TypeID, EnumError, EnumErrorMessage};
//==================================================================================================

fn benchmark_evo_version(c: &mut Criterion) {
    c.bench_function("evo_version", |b| {
        b.iter(|| {
            black_box(EnumError::InternalError.get_evo_version())
        })
    });
}
//--------------------------------------------------------------------------------------------------
fn benchmark_type_id_creation(c: &mut Criterion) {
    c.bench_function("type_id_creation", |b| {
        b.iter(|| {
            let id: TypeID = black_box([0u8; 32]);
            black_box(id)
        })
    });
}
//--------------------------------------------------------------------------------------------------
fn benchmark_enum_error_simple_creation(c: &mut Criterion) {
    c.bench_function("enum_error_simple_creation", |b| {
        b.iter(|| {
            let error = EnumErrorMessage::Simple(
                black_box(EnumError::InternalError),
                black_box("Test error".to_string()),
            );
            black_box(error)
        })
    });
}
//--------------------------------------------------------------------------------------------------
fn benchmark_enum_error_stack_creation(c: &mut Criterion) {
    c.bench_function("enum_error_stack_creation", |b| {
        b.iter(|| {
            let error = EnumErrorMessage::Stack(
                black_box(EnumError::NotValidApi),
                black_box("API error".to_string()),
                black_box("Stack trace".to_string()),
            );
            black_box(error)
        })
    });
}
//--------------------------------------------------------------------------------------------------
fn benchmark_enum_error_ai_creation(c: &mut Criterion) {
    c.bench_function("enum_error_ai_creation", |b| {
        b.iter(|| {
            let error = EnumErrorMessage::Ai(
                black_box(EnumError::NotValidData),
                black_box(1),
                black_box(2),
                black_box(42),
                black_box("AI error".to_string()),
            );
            black_box(error)
        })
    });
}
//--------------------------------------------------------------------------------------------------
criterion_group!(
    benches,
    benchmark_evo_version,
    benchmark_type_id_creation,
    benchmark_enum_error_simple_creation,
    benchmark_enum_error_stack_creation,
    benchmark_enum_error_ai_creation
);
//--------------------------------------------------------------------------------------------------
criterion_main!(benches);
//==================================================================================================