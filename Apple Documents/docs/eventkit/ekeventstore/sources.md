---
title: "sources"
path: /documentation/eventkit/ekeventstore/sources
url: https://developer.apple.com/documentation/eventkit/ekeventstore/sources
kind: property
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# sources

*Instance Property*

An unordered array of objects that represent accounts that contain calendars.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var sources: [EKSource] { get }
```

## Discussion

Although this property is an array, the order of the elements in the array isn’t guaranteed.

## See Also

### Accessing account sources

- [`delegateSources`](delegatesources.md) — The event sources delegated to the person using your app.
- [`source(withIdentifier:)`](source(withidentifier_)~5f074e.md) — Locates an event source with the specified identifier.
