---
title: "Activity.ContentStateUpdates"
path: /documentation/activitykit/activity/contentstateupdates-swift.struct
url: https://developer.apple.com/documentation/activitykit/activity/contentstateupdates-swift.struct
kind: struct
module: ActivityKit
platforms: "iOS 16.1+ (deprecated 16.2), iPadOS 16.1+ (deprecated 16.2)"
---

# Activity.ContentStateUpdates

*Structure*

A structure that offers functionality to observe changes to the dynamic content of a Live Activity.

**Availability:** iOS 16.1+ (deprecated 16.2), iPadOS 16.1+ (deprecated 16.2)

```swift
struct ContentStateUpdates
```

## Topics

### Creating an iterator

- [`makeAsyncIterator()`](contentstateupdates-swift.struct/makeasynciterator().md) — Creates the asynchronous iterator that produces results from this asynchronous sequence. *(deprecated)*
- [`Activity.ContentStateUpdates.Iterator`](contentstateupdates-swift.struct/iterator.md) — An iterator for accessing individual data entries from the series. *(deprecated)*
- [`Activity.ContentStateUpdates.Element`](contentstateupdates-swift.struct/element.md) — The type of element this asynchronous sequence produces. *(deprecated)*

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.

## See Also

### Deprecated

- [`request(attributes:contentState:pushType:)`](request(attributes_contentstate_pushtype_)~016ee8.md) — Requests and starts a Live Activity. *(deprecated)*
- [`update(using:)`](update(using_)~6b7932.md) — Updates the dynamic content of the Live Activity. *(deprecated)*
- [`update(using:alertConfiguration:)`](update(using_alertconfiguration_)~e3fd78.md) — Updates the dynamic content of a Live Activity and alerts a person about the Live Activity update. *(deprecated)*
- [`end(using:dismissalPolicy:)`](end(using_dismissalpolicy_)~4b4600.md) — Ends an active Live Activity. *(deprecated)*
- [`contentState`](contentstate-swift.property.md) — The dynamic content of a Live Activity. *(deprecated)*
- [`contentStateUpdates`](contentstateupdates-swift.property.md) — An asynchronous sequence you use to observe changes to the dynamic content of a Live Activity. *(deprecated)*
