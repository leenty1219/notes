---
title: "init(anchor:content:)"
path: /documentation/mapkit/userannotation/init(anchor:content:)-3e78j
url: https://developer.apple.com/documentation/mapkit/userannotation/init(anchor:content:)-3e78j
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(anchor:content:)

*Initializer*

Create an annotation that displays the person’s current location of the user using a custom view.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency init(anchor: UnitPoint = .center, @ViewBuilder content: @escaping () -> Content)
```

## Parameters

- `anchor`: How to anchor the user location indicator around the person’s location. The default is [`center`](../../swiftui/unitpoint/center.md).
- `content`: The custom view used to indicate the person’s location.

## See Also

### Creating a user annotation

- [`init()`](init().md) — Creates an annotation that displays the person’s current location.
- [`init(anchor:)`](init(anchor_)~4e53fb.md) — Creates an annotation that displays the person’s current location using the system styled user location indicator with the specified anchor point.
- [`init(anchor:content:)`](init(anchor_content_)-8u3r4~54262c.md) — Creates an annotation that displays a person’s current location using the system styled user location indicator with the specified anchor point using a custom view.
