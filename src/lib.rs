use worker::{
    console_log, event, Context, Env, MessageBatch, MessageExt, Request, Response, Result,
};

#[event(queue)]
async fn fetch(message_batch: MessageBatch<String>, env: Env, ctx: Context) -> Result<()> {
    for message in message_batch.messages()? {
        let body = message.body();
        console_log!("=================");
        console_log!("{:?}", message);
        console_log!("{:?}", env);
        console_log!("{:?}", ctx);
        console_log!("{}", body);
        message.ack();
    }

    Ok(())
}

#[event(fetch)]
async fn fetch_handler(_req: Request, _env: Env, _ctx: Context) -> Result<Response> {
    Response::empty()
}
