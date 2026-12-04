---
title: "delegate"
path: /documentation/avfoundation/avcontentkeysession/delegate
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysession/delegate
kind: property
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# delegate

*Instance Property*

The content key session’s delegate object.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
weak var delegate: (any AVContentKeySessionDelegate)? { get }
```

## Discussion

Set the session’s delegate using the [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) method.

## See Also

### Managing the delegate object

- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Sets the session’s delegate object and the dispatch queue on which to call the delegate’s methods.
- [`delegateQueue`](delegatequeue.md) — The dispatch queue the session uses to invoke delegate callbacks.
