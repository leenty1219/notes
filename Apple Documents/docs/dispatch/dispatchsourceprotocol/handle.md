---
title: "handle"
path: /documentation/dispatch/dispatchsourceprotocol/handle
url: https://developer.apple.com/documentation/dispatch/dispatchsourceprotocol/handle
kind: property
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# handle

*Instance Property*

Returns the underlying system handle associated with the specified dispatch source.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var handle: UInt { get }
```

## See Also

### Getting the Dispatch Source Attributes

- [`data`](data.md) — Returns pending data for the dispatch source.
- [`mask`](mask.md) — Returns the mask of events monitored by the dispatch source.
