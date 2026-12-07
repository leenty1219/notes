---
title: "mightDrift(relativeTo:)"
path: /documentation/coremedia/cmclock/mightdrift(relativeto:)
url: https://developer.apple.com/documentation/coremedia/cmclock/mightdrift(relativeto:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# mightDrift(relativeTo:)

*Instance Method*

Returns a Boolean value that indicates whether it’s possible for one timebase or clock to drift relative to another.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func mightDrift(relativeTo otherClock: CMClock) -> Bool
```

## Parameters

- `otherClock`: The clock to compare to.
