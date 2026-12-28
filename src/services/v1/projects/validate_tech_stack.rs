//! Validates and normalizes the 6-category `techStack` payload.

use crate::dto::v1::projects::TechStackDto;
use crate::errors::FieldError;
use crate::utils::validation::normalize_tag_list;

const MAX_TAG_CHARS: usize = 50;

/// Normalizes all 6 tech stack tag lists (trimming, length caps, case-insensitive deduplication).
pub fn normalize_tech_stack(stack: TechStackDto, fields: &mut Vec<FieldError>) -> TechStackDto {
    TechStackDto {
        languages: normalize_tag_list(
            stack.languages,
            "techStack.languages",
            10,
            MAX_TAG_CHARS,
            fields,
        ),
        frameworks: normalize_tag_list(
            stack.frameworks,
            "techStack.frameworks",
            15,
            MAX_TAG_CHARS,
            fields,
        ),
        web3_tech: normalize_tag_list(
            stack.web3_tech,
            "techStack.web3Tech",
            15,
            MAX_TAG_CHARS,
            fields,
        ),
        ai_and_ml: normalize_tag_list(
            stack.ai_and_ml,
            "techStack.aiAndMl",
            15,
            MAX_TAG_CHARS,
            fields,
        ),
        databases_and_infra: normalize_tag_list(
            stack.databases_and_infra,
            "techStack.databasesAndInfra",
            15,
            MAX_TAG_CHARS,
            fields,
        ),
        other_tools: normalize_tag_list(
            stack.other_tools,
            "techStack.otherTools",
            15,
            MAX_TAG_CHARS,
            fields,
        ),
    }
}
