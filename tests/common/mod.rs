use pleatwake::protocol::Session;
use serde_json::Value;

pub fn send(game: &mut Session, request: Value) -> Value {
    let reply = game.handle(&request.to_string());
    assert_eq!(reply["ok"], true, "{request}: {reply}");
    reply
}
