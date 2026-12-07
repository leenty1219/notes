---
title: "CMClockInvalidate(_:)"
path: /documentation/coremedia/cmclockinvalidate(_:)
url: https://developer.apple.com/documentation/coremedia/cmclockinvalidate(_:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMClockInvalidate(_:)

*Function*

Stops the clock.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMClockInvalidate(_ clock: CMClock)
```

## Parameters

- `clock`: The clock to stop.

## Discussion

After invalidation, the clock returns errors from all APIs. Only the owner of the clock should call this function.
