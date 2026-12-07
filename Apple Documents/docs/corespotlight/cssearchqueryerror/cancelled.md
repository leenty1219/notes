---
title: "cancelled"
path: /documentation/corespotlight/cssearchqueryerror/cancelled
url: https://developer.apple.com/documentation/corespotlight/cssearchqueryerror/cancelled
kind: property
module: Core Spotlight
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, visionOS 1.0+"
---

# cancelled

*Type Property*

The query stopped because someone canceled it.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, visionOS 1.0+

```swift
static var cancelled: CSSearchQueryError.Code { get }
```

## Discussion

The system reports this error if your code called the [`cancel()`](../csuserquery/cancel().md) method.

## See Also

### Getting the error codes

- [`indexUnreachable`](indexunreachable.md) — The index is unreachable.
- [`invalidQuery`](invalidquery.md) — The query is syntactically invalid or specifies items that your app doesn’t have access to.
- [`unknown`](unknown.md) — An unknown error occurred.
