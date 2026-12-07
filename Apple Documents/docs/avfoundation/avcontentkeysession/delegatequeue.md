---
title: "delegateQueue"
path: /documentation/avfoundation/avcontentkeysession/delegatequeue
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysession/delegatequeue
kind: property
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# delegateQueue

*Instance Property*

The dispatch queue the session uses to invoke delegate callbacks.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
var delegateQueue: dispatch_queue_t? { get }
```

## See Also

### Managing the delegate object

- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Sets the session’s delegate object and the dispatch queue on which to call the delegate’s methods.
- [`delegate`](delegate.md) — The content key session’s delegate object.
