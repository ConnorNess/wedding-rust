use app::models::{Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_default_to_guest(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    assert_eq!(user.role, Role::Guest);
    Ok(())
}

#[laravel::test]
async fn multiple_people_can_be_betrothed(_app: Application) -> laravel::Result<()> {
    for index in 0..3 {
        let user = create!(User {
            name: format!("Partner {index}"),
            email: format!("partner{index}@example.com"),
            password: "test-password",
            role: Role::Betrothed,
        })
        .await?;
        assert_eq!(User::find_or_fail(user.id).await?.role, Role::Betrothed);
    }
    Ok(())
}
