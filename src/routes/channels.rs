use laravel::auth::Authenticated;
use laravel::broadcast::Channels;
use laravel::routing::Params;

use crate::models::User;

pub fn routes(channel: &mut Channels) {
    channel.private(
        "example-channel.{id}",
        |Authenticated(user): Authenticated<User>, Params(id): Params<u64>| async move { Ok(id == user.id) },
    );
}
