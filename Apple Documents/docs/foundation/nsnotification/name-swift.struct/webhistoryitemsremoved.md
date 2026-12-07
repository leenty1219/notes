---
title: "WebHistoryItemsRemoved"
path: /documentation/foundation/nsnotification/name-swift.struct/webhistoryitemsremoved
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/webhistoryitemsremoved
kind: property
module: Foundation
platforms: "macOS 10.3+ (deprecated 10.14)"
---

# WebHistoryItemsRemoved

*Type Property*

Posted when items have been removed from the web history.

**Availability:** macOS 10.3+ (deprecated 10.14)

```swift
static let WebHistoryItemsRemoved: NSNotification.Name
```

## Discussion

The notification object is the web history from which the history items were removed. The `userInfo` dictionary contains the following information:

| Key | Value |
|---|---|
| @“WebHistoryItemsKey” | An [`NSArray`](../../nsarray.md) object containing the removed items. |

## See Also

### Related Documentation

- [`removeItems(_:)`](../../../webkit/webhistory/removeitems(__)~082538.md) — Removes the specified items from the web history. *(deprecated)*

### WebKit

- [`WebHistoryAllItemsRemoved`](webhistoryallitemsremoved.md) — Posted when all history items have been removed from the web history. *(deprecated)*
- [`WebHistoryItemChanged`](webhistoryitemchanged.md) — Posted by a WebHistoryItem object when the value of the history item’s title, alternate title, URL strings, or last visited interval changes. *(deprecated)*
- [`WebHistoryItemsAdded`](webhistoryitemsadded.md) — Posted when history items have been added to a web history. *(deprecated)*
- [`WebHistoryLoaded`](webhistoryloaded.md) — Posted when web history items have been loaded from a URL. *(deprecated)*
- [`WebHistorySaved`](webhistorysaved.md) — Posted when web history items have been saved to a URL. *(deprecated)*
- [`WebPreferencesChanged`](webpreferenceschanged.md) — Posted when the web preference settings are changed. *(deprecated)*
- [`WebViewDidBeginEditing`](webviewdidbeginediting.md) — Posted when a web view begins any operation that changes its contents in response to user editing. *(deprecated)*
- [`WebViewDidChange`](webviewdidchange.md) — Posted when a web view performs any operation that changes its contents in response to user editing. *(deprecated)*
- [`WebViewDidChangeSelection`](webviewdidchangeselection.md) — Posted when a web view changes its typing selection. *(deprecated)*
- [`WebViewDidChangeTypingStyle`](webviewdidchangetypingstyle.md) — Posted when a web view changes its typing style. *(deprecated)*
- [`WebViewDidEndEditing`](webviewdidendediting.md) — Posted when a web view ends any operation that changes its contents in response to user editing. *(deprecated)*
- [`WebViewProgressEstimateChanged`](webviewprogressestimatechanged.md) — Posted by a WebView object when the estimated progress value of a load changes. *(deprecated)*
- [`WebViewProgressFinished`](webviewprogressfinished.md) — Posted by a WebView object when the load has finished. *(deprecated)*
- [`WebViewProgressStarted`](webviewprogressstarted.md) — Posted by a WebView object when a load begins, including a load that is initiated in a subframe. *(deprecated)*
