use crate::error::AppError;
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::{
    models::{Agent, Skill},
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_skills).post(create_skill))
        .route(
            "/{id}",
            get(get_skill).put(update_skill).delete(delete_skill),
        )
        .route("/{id}/promote", post(promote_skill))
        .route("/{id}/demote", post(demote_skill))
        .route("/{id}/ai-review", post(ai_review_skill))
        .route("/{id}/sync-embeddings", post(sync_skill_embeddings))
}

pub async fn list_skills(State(pool): State<PgPool>) -> Result<Json<Vec<Skill>>, AppError> {
    let skills = sqlx::query_as::<_, Skill>(
        "SELECT id, name, description, definition, tags, current_version, owner_id, attached_skills, attached_tools, input_schema, output_schema, implementation, implements_traits, uses_traits FROM skills ORDER BY created_at DESC"
    )
    .fetch_all(&pool)
    .await
    ?;
    Ok(Json(skills))
}

pub async fn get_skill(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<Skill>, AppError> {
    let skill = sqlx::query_as::<_, Skill>(
        "SELECT id, name, description, definition, tags, current_version, owner_id, attached_skills, attached_tools, input_schema, output_schema, implementation, implements_traits, uses_traits FROM skills WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    ?
    .ok_or(AppError::NotFound("Skill not found".to_string()))?;
    Ok(Json(skill))
}

pub async fn create_skill(
    State(pool): State<PgPool>,
    Json(payload): Json<Skill>,
) -> Result<(StatusCode, Json<Skill>), AppError> {
    let skill_id = payload.id.unwrap_or_else(Uuid::new_v4);
    let input_schema = payload
        .input_schema
        .clone()
        .unwrap_or_else(|| serde_json::json!({}));
    let output_schema = payload
        .output_schema
        .clone()
        .unwrap_or_else(|| serde_json::json!({}));
    let implementation = payload
        .implementation
        .clone()
        .unwrap_or_else(|| serde_json::json!({}));
    let current_version = if payload.current_version.is_empty()
        || payload.current_version == "0"
        || payload.current_version == "1"
    {
        "1.0.0".to_string()
    } else {
        payload.current_version.clone()
    };

    tracing::info!(
        "Creating skill '{}' (ID: {}, version: {})",
        payload.name,
        skill_id,
        current_version
    );

    let row = sqlx::query(
        r#"
        INSERT INTO skills (id, name, description, definition, tags, current_version, owner_id, attached_skills, attached_tools, input_schema, output_schema, implementation, implements_traits, uses_traits)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
        ON CONFLICT (name) DO UPDATE SET
            description = EXCLUDED.description,
            definition = EXCLUDED.definition,
            tags = EXCLUDED.tags,
            current_version = EXCLUDED.current_version,
            owner_id = EXCLUDED.owner_id,
            attached_skills = EXCLUDED.attached_skills,
            attached_tools = EXCLUDED.attached_tools,
            input_schema = EXCLUDED.input_schema,
            output_schema = EXCLUDED.output_schema,
            implementation = EXCLUDED.implementation,
            implements_traits = EXCLUDED.implements_traits,
            uses_traits = EXCLUDED.uses_traits,
            updated_at = NOW()
        RETURNING id
        "#,
    )
    .bind(skill_id)
    .bind(&payload.name)
    .bind(&payload.description)
    .bind(&payload.definition)
    .bind(&payload.tags)
    .bind(&current_version)
    .bind(payload.owner_id)
    .bind(&payload.attached_skills)
    .bind(&payload.attached_tools)
    .bind(input_schema)
    .bind(output_schema)
    .bind(implementation)
    .bind(&payload.implements_traits)
    .bind(&payload.uses_traits)
    .fetch_one(&pool)
    .await
    ?;

    let final_id: Uuid = row.get("id");
    let mut response_skill = payload.clone();
    response_skill.id = Some(final_id);
    response_skill.current_version = current_version;

    // Automatically sync embeddings with reverse references
    let prompt_str = &payload.definition;
    if let Err(e) = crate::webserver::search::sync_entity_embeddings(
        &pool,
        final_id,
        crate::models::search::EntityType::Skills,
        &payload.name,
        Some(payload.description.as_str()),
        &[("definition", prompt_str.as_str())],
    )
    .await
    {
        tracing::warn!(error = %e, skill_id = %final_id, "Failed to sync skill embeddings");
    }

    tracing::info!(
        "Skill '{}' saved successfully (ID: {})",
        payload.name,
        final_id
    );

    Ok((StatusCode::CREATED, Json(response_skill)))
}

pub async fn update_skill(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
    Json(payload): Json<Skill>,
) -> Result<Json<Skill>, AppError> {
    tracing::info!("Updating skill '{}' (ID: {})", payload.name, id);
    let input_schema = payload
        .input_schema
        .clone()
        .unwrap_or_else(|| serde_json::json!({}));
    let output_schema = payload
        .output_schema
        .clone()
        .unwrap_or_else(|| serde_json::json!({}));
    let implementation = payload
        .implementation
        .clone()
        .unwrap_or_else(|| serde_json::json!({}));
    let current_version = crate::models::bump_minor_version(&payload.current_version);

    sqlx::query(
        r#"
        UPDATE skills
        SET name = $1, description = $2, definition = $3, tags = $4, current_version = $5, attached_skills = $6, attached_tools = $7, input_schema = $8, output_schema = $9, implementation = $10, implements_traits = $11, uses_traits = $12, updated_at = NOW()
        WHERE id = $13
        "#,
    )
    .bind(&payload.name)
    .bind(&payload.description)
    .bind(&payload.definition)
    .bind(&payload.tags)
    .bind(&current_version)
    .bind(&payload.attached_skills)
    .bind(&payload.attached_tools)
    .bind(input_schema)
    .bind(output_schema)
    .bind(implementation)
    .bind(&payload.implements_traits)
    .bind(&payload.uses_traits)
    .bind(id)
    .execute(&pool)
    .await
    ?;

    let mut response_skill = payload.clone();
    response_skill.current_version = current_version;

    // Automatically sync embeddings with reverse references
    let prompt_str = &payload.definition;
    if let Err(e) = crate::webserver::search::sync_entity_embeddings(
        &pool,
        id,
        crate::models::search::EntityType::Skills,
        &payload.name,
        Some(payload.description.as_str()),
        &[("definition", prompt_str.as_str())],
    )
    .await
    {
        tracing::warn!(error = %e, skill_id = %id, "Failed to sync skill embeddings");
    }

    tracing::info!("Skill '{}' updated successfully (ID: {})", payload.name, id);
    Ok(Json(response_skill))
}

pub async fn delete_skill(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    tracing::info!("Deleting skill (ID: {})", id);
    sqlx::query("DELETE FROM skills WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await?;

    // Purge embeddings for the deleted skill
    crate::webserver::search::purge_entity_embeddings(&pool, id).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn promote_skill(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<Agent>), AppError> {
    let skill_row = sqlx::query(
        "SELECT name, description, owner_id, implements_traits, uses_traits FROM skills WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    ?
    .ok_or(AppError::NotFound("Skill not found".to_string()))?;

    let name: String = skill_row.try_get("name")?;
    let description: String = skill_row.try_get("description")?;
    let owner_id: Uuid = skill_row.try_get("owner_id")?;
    let implements_traits: Vec<String> = skill_row.try_get("implements_traits")?;
    let uses_traits: Vec<String> = skill_row.try_get("uses_traits")?;

    let agent_id = Uuid::new_v4();
    let agent_definition = serde_json::json!({
        "promoted_from_skill_id": id,
        "instructions": description
    });

    sqlx::query(
        r#"
        INSERT INTO agents (id, name, description, current_version, owner_id, agent_definition, implements_traits, uses_traits)
        VALUES ($1, $2, $3, '1.0.0', $4, $5, $6, $7)
        "#,
    )
    .bind(agent_id)
    .bind(&name)
    .bind(&description)
    .bind(owner_id)
    .bind(&agent_definition)
    .bind(&implements_traits)
    .bind(&uses_traits)
    .execute(&pool)
    .await
    ?;

    // Purge skill embeddings and sync under agents
    crate::webserver::search::purge_entity_embeddings(&pool, id).await?;
    if let Err(e) = crate::webserver::search::sync_entity_embeddings(
        &pool,
        agent_id,
        crate::models::search::EntityType::Agents,
        &name,
        Some(&description),
        &[("prompt", &description)],
    )
    .await
    {
        tracing::warn!(error = %e, agent_id = %agent_id, "Failed to sync promoted agent embeddings");
    }

    Ok((
        StatusCode::CREATED,
        Json(Agent {
            id: Some(agent_id),
            name,
            description,
            tags: vec![],
            implements_traits,
            uses_traits,
            attached_tools: vec![],
            attached_agents: vec![],
            attached_skills: vec![],
            current_version: "1.0.0".to_string(),
            owner_id,
            judge_threshold: 0.8,
            input_guardrails: vec![],
            output_guardrails: vec![],
            guardrail_config: None,
            read_groups: vec![],
            write_groups: vec![],
            execute_groups: vec![],
            agent_definition,
            model: serde_json::json!({}),
            archived_at: None,
        }),
    ))
}

pub async fn demote_skill(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let skill_row = sqlx::query("SELECT name, description, owner_id FROM skills WHERE id = $1")
        .bind(id)
        .fetch_optional(&pool)
        .await?
        .ok_or(AppError::NotFound("Skill not found".to_string()))?;

    let name: String = skill_row.try_get("name")?;
    let description: String = skill_row.try_get("description")?;
    let owner_id: Uuid = skill_row.try_get("owner_id")?;

    let agent_id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO agents (id, name, description, current_version, owner_id)
        VALUES ($1, $2, $3, '1.0.0', $4)
        "#,
    )
    .bind(agent_id)
    .bind(format!("Demoted_{}", name))
    .bind(&description)
    .bind(owner_id)
    .execute(&pool)
    .await?;

    Ok(Json(serde_json::json!({
        "skill_id": id,
        "demoted_to_agent_id": agent_id,
        "status": "demoted"
    })))
}

pub async fn sync_skill_embeddings(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<crate::models::SyncEmbeddingsResponse>, AppError> {
    let skill_row = sqlx::query("SELECT name, description, definition FROM skills WHERE id = $1")
        .bind(id)
        .fetch_optional(&pool)
        .await?;

    let skill_row = match skill_row {
        Some(row) => row,
        None => return Err(AppError::NotFound("Skill not found".to_string())),
    };

    let name: String = skill_row.try_get("name")?;
    let description: String = skill_row.try_get("description")?;
    let definition: String = skill_row.try_get("definition")?;

    let count = crate::webserver::search::sync_entity_embeddings(
        &pool,
        id,
        crate::models::search::EntityType::Skills,
        &name,
        Some(description.as_str()),
        &[("definition", &definition)],
    )
    .await?;

    Ok(Json(crate::models::SyncEmbeddingsResponse {
        status: "success".to_string(),
        entity_id: id,
        embeddings_created: count,
    }))
}

pub async fn ai_review_skill(
    State(state): State<AppState>,
    Path(skill_id): Path<Uuid>,
    Json(payload): Json<crate::models::ReviewSkillRequest>,
) -> Result<Json<crate::models::ReviewSkillResponse>, AppError> {
    // 1. Gather similarities from pgvector
    let raw_search_results = sqlx::query(
        "
        SELECT e.entity_id, e.entity_type, e.content, s.name, s.description
        FROM entity_embeddings e
        JOIN skills s ON e.entity_id = s.id
        WHERE e.entity_type = 'skill'
          AND e.entity_id != $1
        ORDER BY e.embedding <=> (
            SELECT embedding FROM entity_embeddings WHERE entity_id = $1 AND entity_type = 'skill' LIMIT 1
        )
        LIMIT 5;
        "
    )
    .bind(skill_id)
    .fetch_all(&state.pool)
    .await
    ?;

    let mut similar_skills_context = String::new();
    let mut similarities: Vec<crate::models::SimilarSkillInfo> = Vec::new();
    for row in raw_search_results.iter() {
        let id: Uuid = row.try_get("entity_id")?;
        let name: String = row.try_get("name")?;
        let desc: String = row.try_get("description")?;
        let _content: String = row.try_get("content")?;

        // Don't include the target review skill in similarities if it matched
        if id == payload.reviewer_skill_id.unwrap_or_default() {
            continue;
        }

        similar_skills_context.push_str(&format!(
            "Skill Name: {}\nDescription: {}\n---\n",
            name, desc
        ));
        similarities.push(crate::models::SimilarSkillInfo {
            id,
            name,
            description: desc,
            overlap_reasoning: String::new(),
        });
    }

    // 2. Determine reviewer prompt
    let mut system_prompt = "You are an expert AI skill reviewer and architect. Your job is to review skill descriptions, provide constructive feedback, and suggest a rewritten description that is clear, complete, and well-formatted. Also, evaluate overlaps with similar skills and provide reasoning for the overlap.".to_string();

    if let Some(reviewer_id) = payload.reviewer_skill_id {
        let reviewer_row =
            sqlx::query("SELECT name, description, definition FROM skills WHERE id = $1")
                .bind(reviewer_id)
                .fetch_optional(&state.pool)
                .await?;

        if let Some(r) = reviewer_row {
            let def: String = r.get("definition");
            if !def.trim().is_empty() {
                system_prompt = def;
            } else {
                let name: String = r.get("name");
                let desc: String = r.get("description");
                system_prompt = format!("You are an AI skill named {}. {}", name, desc);
            }
        }
    }

    // 3. Construct LLM Call
    let builder = rig_core::providers::ollama::Client::builder()
        .base_url(state.config.llm.ollama_url.as_str())
        .api_key(rig_core::client::Nothing);

    let ollama_client = builder.build()?;

    let prompt = format!(
        "Review the following skill.\nSkill Name: {}\nTags: {}\n\nCurrent Description:\n{}\n\nSimilar Existing Skills in the system:\n{}\n\nPlease provide your response in valid JSON format with the following keys:\n- \"feedback\": A string with your review feedback.\n- \"suggested_rewrite\": A string with the improved description.\n- \"similar_skills\": An array of objects, each containing \"id\", \"name\", \"description\", and \"overlap_reasoning\". You MUST match the IDs from the provided Similar Existing Skills list if you include them. You can omit a similar skill if you don't think there's a meaningful overlap.",
        payload.skill_name,
        payload.skill_tags.join(", "),
        payload.current_description,
        similar_skills_context
    );

    use rig::prelude::{AgentClientExt, Prompt};
    let agent = ollama_client
        .agent(&state.config.llm.model)
        .preamble(&system_prompt)
        .build();

    let output_text = agent.prompt(&prompt).await?;

    // Parse the LLM output as JSON (stripping optional markdown code fences)
    let cleaned_output = output_text
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();
    let mut parsed_response: crate::models::ReviewSkillResponse =
        serde_json::from_str(cleaned_output).map_err(|e| {
            AppError::LlmExtractionError(format!(
                "Failed to parse LLM JSON response: {}. Raw output: {}",
                e, output_text
            ))
        })?;

    // In case the LLM generates string overlaps rather than structured array, fallback
    if parsed_response.similar_skills.is_empty() && !similarities.is_empty() {
        parsed_response.similar_skills = similarities;
    }

    Ok(Json(parsed_response))
}
