use worker::{event, Context, Env, MessageBatch, Request, Response, Result, console_log, MessageExt};

#[event(queue)]
async fn fetch(message_batch: MessageBatch<String>, _env: Env, _ctx: Context) -> Result<()> {
    for message in message_batch.messages()? {
        let body = message.body();
        console_log!("=================");
        console_log!("{:?}", message);
        console_log!("{}", body);
        message.ack();
    }

    Ok(())
}
