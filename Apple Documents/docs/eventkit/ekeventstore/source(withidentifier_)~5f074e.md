---
title: "source(withIdentifier:)"
path: /documentation/eventkit/ekeventstore/source(withidentifier:)
url: https://developer.apple.com/documentation/eventkit/ekeventstore/source(withidentifier:)
kind: method
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# source(withIdentifier:)

*Instance Method*

Locates an event source with the specified identifier.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
func source(withIdentifier identifier: String) -> EKSource?
```

## Parameters

- `identifier`: The source’s unique identifier.

## Return Value

The source with the specified identifier, or `nil` if the source isn’t found.

## See Also

### Accessing account sources

- [`sources`](sources.md) — An unordered array of objects that represent accounts that contain calendars.
- [`delegateSources`](delegatesources.md) — The event sources delegated to the person using your app.
