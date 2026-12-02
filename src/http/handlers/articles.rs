use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::features::articles as article_rules;
use crate::models::{Article, User};

#[laravel::input(fills = Article)]
#[validate(authenticated)]
pub struct ArticleInput {
    #[validate(required, max_length(180))]
    pub title: String,
    #[validate(max_length(300))]
    pub excerpt: Option<String>,
    #[validate(required)]
    pub body: String,
}

/// Public feed: published stories only.
pub async fn index() -> laravel::Result<Page> {
    let records = Article::query()
        .filter(Article::status.eq("published"))
        .order_by(Article::published_at.desc())
        .limit(30)
        .get()
        .await?;

    let articles = records.iter().map(article_rules::summarize).collect::<Vec<_>>();

    Ok(inertia::render("Articles/Index", props! { articles }))
}

/// Public article page. Drafts are intentionally indistinguishable from missing stories.
pub async fn show(Params(id): Params<i64>) -> laravel::Result<Page> {
    let article = Article::query()
        .filter(Article::id.eq(id))
        .filter(Article::status.eq("published"))
        .first_or_fail()
        .await?;

    let reading_minutes = article_rules::reading_time_minutes(&article.body);

    Ok(inertia::render("Articles/Show", props! { article, reading_minutes }))
}

/// Authenticated author's own stories, including drafts.
pub async fn mine(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let records = Article::query()
        .filter(Article::user_id.eq(user.id))
        .order_by(Article::updated_at.desc())
        .get()
        .await?;

    let articles = records.iter().map(article_rules::summarize).collect::<Vec<_>>();

    Ok(inertia::render("Articles/Mine", props! { articles }))
}

pub async fn create_page(_user: Authenticated<User>) -> Page {
    inertia::render("Articles/Editor", props! {
        article => Option::<Article>::None
    })
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ArticleInput>,
) -> laravel::Result<Redirect> {
    create!(Article {
        user_id: user.id,
        status: "draft",
        ..&input
    })
    .await?;

    Ok(redirect!(crate::http::handlers::articles::mine))
}

pub async fn edit(
    Params(id): Params<i64>,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Page> {
    let article = owned_article(id, user.id).await?;

    Ok(inertia::render("Articles/Editor", props! { article }))
}

pub async fn update(
    Params(id): Params<i64>,
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ArticleInput>,
) -> laravel::Result<Redirect> {
    let mut article = owned_article(id, user.id).await?;
    article.update().fill(&input).await?;

    Ok(redirect!(crate::http::handlers::articles::mine))
}

pub async fn publish(
    Params(id): Params<i64>,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Redirect> {
    owned_article(id, user.id).await?;

    Article::query()
        .filter(Article::id.eq(id))
        .filter(Article::user_id.eq(user.id))
        .update()
        .status("published")
        .published_at(laravel::now())
        .await?;

    Ok(redirect!(crate::http::handlers::articles::mine))
}

pub async fn destroy(
    Params(id): Params<i64>,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Redirect> {
    let article = owned_article(id, user.id).await?;
    article.delete().await?;

    Ok(redirect!(crate::http::handlers::articles::mine))
}

/// Returning 404 for a non-owned record avoids revealing whether another user's ID exists.
async fn owned_article(id: i64, user_id: i64) -> laravel::Result<Article> {
    Article::query()
        .filter(Article::id.eq(id))
        .filter(Article::user_id.eq(user_id))
        .first_or_fail()
        .await
}
