// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: Copyright (c) 2026 John Ray <996351336@qq.com>

//! Browser class — Target domain methods (flat on `Browser`).

use zuqe_zapi::*;

use crate::{args, class_browser::with_browser_payload};

/// `browser.getTargets()`
///
/// `Target.getTargets` answers `{ targetInfos: [...] }`; that wrapper is passed
/// through as-is, so the declaration says `Promise<{ targetInfos: TargetInfo[] }>`
/// rather than an array.
pub(crate) fn js_browser_get_targets<'a>(
    cx: ZqCtx<'a>,
    cc: ZqCallInfo<'a>,
) -> Result<ZqValue<'a>, ZqError> {
    let client = with_browser_payload(cx, cc.this(), |p| p.client.clone())?;
    cx.promise_with_future::<_, String, _, _>(
        ZqPromiseKeepAlive::Always,
        async move { client.send("Target.getTargets", None, None).await },
        None,
        &[],
        |cx, v| ZqValue::from_json(cx, &v),
    )
}

/// `browser.listPages()`
pub(crate) fn js_browser_list_pages<'a>(
    cx: ZqCtx<'a>,
    cc: ZqCallInfo<'a>,
) -> Result<ZqValue<'a>, ZqError> {
    let client = with_browser_payload(cx, cc.this(), |p| p.client.clone())?;
    cx.promise_with_future::<_, String, _, _>(
        ZqPromiseKeepAlive::Always,
        async move {
            let v = client.send("Target.getTargets", None, None).await?;
            let pages = v
                .get("targetInfos")
                .and_then(|a| a.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter(|t| t.get("type").and_then(|x| x.as_str()) == Some("page"))
                        .cloned()
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            Ok(serde_json::Value::Array(pages))
        },
        None,
        &[],
        |cx, v| ZqValue::from_json(cx, &v),
    )
}

/// `browser.newContext()`
pub(crate) fn js_browser_new_context<'a>(
    cx: ZqCtx<'a>,
    cc: ZqCallInfo<'a>,
) -> Result<ZqValue<'a>, ZqError> {
    let client = with_browser_payload(cx, cc.this(), |p| p.client.clone())?;
    cx.promise_with_future::<_, String, _, _>(
        ZqPromiseKeepAlive::Always,
        async move {
            let v = client
                .send("Target.createBrowserContext", None, None)
                .await?;
            Ok(v.get("browserContextId")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string())
        },
        None,
        &[],
        |cx, id| ZqValue::new_string(cx, &id),
    )
}

/// `browser.disposeContext(contextId)`
pub(crate) fn js_browser_dispose_context<'a>(
    cx: ZqCtx<'a>,
    cc: ZqCallInfo<'a>,
) -> Result<ZqValue<'a>, ZqError> {
    let context_id = args::arg_string(cx, &cc, 0, "contextId")?;
    let client = with_browser_payload(cx, cc.this(), |p| p.client.clone())?;
    cx.promise_with_future::<_, String, _, _>(
        ZqPromiseKeepAlive::Always,
        async move {
            client
                .send(
                    "Target.disposeBrowserContext",
                    Some(serde_json::json!({ "browserContextId": context_id })),
                    None,
                )
                .await?;
            Ok(())
        },
        None,
        &[],
        |_, ()| Ok(ZqValue::undefined()),
    )
}
