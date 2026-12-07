---
title: "convertTime(_:to:)"
path: /documentation/coremedia/cmsyncprotocol/converttime(_:to:)
url: https://developer.apple.com/documentation/coremedia/cmsyncprotocol/converttime(_:to:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# convertTime(_:to:)

*Instance Method*

Converts a time from one timebase or clock to another timebase or clock.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func convertTime<T>(_ time: CMTime, to clockOrTimebase: T) -> CMTime where T : CMSyncProtocol
```

## Parameters

- `time`: The time to convert from.
- `clockOrTimebase`: The clock or time to convert to.
