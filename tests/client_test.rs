use polyedge::{GetLeaderboardParams, GetMarketParams, GetSessionHistoryParams, PolyEdgeClient};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// The requests the REST methods send: path, and only the query parameters that were set.
#[tokio::test]
async fn test_request_urls() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let mut sent = Vec::new();
        while sent.len() < 6 {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                request.push(socket.read_u8().await.unwrap());
            }
            let request = String::from_utf8(request).unwrap();
            sent.push(request.split(' ').nth(1).unwrap().to_string());
            socket
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}")
                .await
                .unwrap();
        }
        sent
    });

    // Only the requests matter: `{}` does not decode into every response type.
    let c = PolyEdgeClient::new("key").with_urls(url.clone(), url);
    let _ = c.analytics().get_leaderboard(None, None).await;
    let _ = c
        .analytics()
        .get_leaderboard_with(&GetLeaderboardParams {
            limit: Some(5),
            offset: Some(10),
            tag: Some("pop-culture".into()),
            min_roi: Some(-1.5),
            min_pnl: Some(0),
            ..Default::default()
        })
        .await;
    let _ = c
        .analytics()
        .get_market_with("7", &GetMarketParams { include_orders: Some(true) })
        .await;
    let _ = c.analytics().get_trader_market_orders("0xa", "7").await;
    let _ = c
        .streams()
        .get_session_history_with(&GetSessionHistoryParams { stream_id: Some("a b&c".into()) })
        .await;
    let _ = c.account().get_ledger().await;

    assert_eq!(
        server.await.unwrap(),
        [
            "/v2/analytics/leaderboard",
            "/v2/analytics/leaderboard?tag=pop-culture&limit=5&offset=10&min_roi=-1.5&min_pnl=0",
            "/v2/markets/7?include_orders=true",
            "/v2/traders/0xa/markets/7/orders",
            "/sessions/history?stream_id=a+b%26c",
            "/v2/user/ledger",
        ]
    );
}
