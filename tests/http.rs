use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_login_when_opening_their_stories(app: Application) {
    app.get("/my/stories")
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn guests_cannot_create_stories(app: Application) {
    app.post("/stories")
        .form([("title", "A draft"), ("body", "Some useful notes")])
        .await
        .assert_redirect_to("/login");
}
