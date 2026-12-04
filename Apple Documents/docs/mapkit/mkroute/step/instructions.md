---
title: "instructions"
path: /documentation/mapkit/mkroute/step/instructions
url: https://developer.apple.com/documentation/mapkit/mkroute/step/instructions
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# instructions

*Instance Property*

The written instructions for following the path that the step represents.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
var instructions: String { get }
```

## Discussion

The framework localizes the string in this property according to the user’s language preferences. You can present this string to the user from your app’s interface.

## See Also

### Getting additional step details

- [`notice`](notice.md) — Additional notices that apply to the step.
- [`distance`](distance.md) — The step distance, in meters.
- [`transportType`](transporttype.md) — The transport type of the step.
