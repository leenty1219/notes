---
title: "invalidQuery"
path: /documentation/corespotlight/cssearchqueryerror/invalidquery
url: https://developer.apple.com/documentation/corespotlight/cssearchqueryerror/invalidquery
kind: property
module: Core Spotlight
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, visionOS 1.0+"
---

# invalidQuery

*Type Property*

The query is syntactically invalid or specifies items that your app doesn’t have access to.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, visionOS 1.0+

```swift
static var invalidQuery: CSSearchQueryError.Code { get }
```

## See Also

### Getting the error codes

- [`cancelled`](cancelled.md) — The query stopped because someone canceled it.
- [`indexUnreachable`](indexunreachable.md) — The index is unreachable.
- [`unknown`](unknown.md) — An unknown error occurred.
