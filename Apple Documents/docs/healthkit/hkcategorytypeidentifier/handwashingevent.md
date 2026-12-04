---
title: "handwashingEvent"
path: /documentation/healthkit/hkcategorytypeidentifier/handwashingevent
url: https://developer.apple.com/documentation/healthkit/hkcategorytypeidentifier/handwashingevent
kind: property
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# handwashingEvent

*Type Property*

A category sample type for handwashing events.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
static let handwashingEvent: HKCategoryTypeIdentifier
```

## Discussion

Use this type to read or share handwashing events. When creating a handwashing event sample, set the value to [`HKCategoryValue.notApplicable`](../hkcategoryvalue/notapplicable.md), and set the duration by specifying different start and end dates. The Health app uses the sample’s duration to determine if the handwashing event completed.

Apple Watch automatically detects and records handwashing events on Apple Watch Series 4 and later.

## See Also

### Self care

- [`toothbrushingEvent`](toothbrushingevent.md) — A category sample type for toothbrushing events.
