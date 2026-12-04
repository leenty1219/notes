---
title: "init(anchor:)"
path: /documentation/mapkit/userannotation/init(anchor:)
url: https://developer.apple.com/documentation/mapkit/userannotation/init(anchor:)
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(anchor:)

*Initializer*

Creates an annotation that displays the person’s current location using the system styled user location indicator with the specified anchor point.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency init(anchor: UnitPoint = .center) where Content == EmptyView
```

## Parameters

- `anchor`: How to anchor the user location indicator around the user’s location. The default is [`center`](../../swiftui/unitpoint/center.md).

## See Also

### Creating a user annotation

- [`init()`](init().md) — Creates an annotation that displays the person’s current location.
- [`init(anchor:content:)`](init(anchor_content_)-8u3r4~54262c.md) — Creates an annotation that displays a person’s current location using the system styled user location indicator with the specified anchor point using a custom view.
- [`init(anchor:content:)`](init(anchor_content_)-3e78j~62eb83.md) — Create an annotation that displays the person’s current location of the user using a custom view.
