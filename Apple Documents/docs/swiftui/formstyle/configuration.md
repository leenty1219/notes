---
title: "FormStyle.Configuration"
path: /documentation/swiftui/formstyle/configuration
url: https://developer.apple.com/documentation/swiftui/formstyle/configuration
kind: typealias
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# FormStyle.Configuration

*Type Alias*

The properties of a form instance.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
typealias Configuration = FormStyleConfiguration
```

## Discussion

You receive a `configuration` parameter of this type — which is an alias for the [`FormStyleConfiguration`](../formstyleconfiguration.md) type — when you implement the required [`makeBody(configuration:)`](makebody(configuration_)~f7928d.md) method in a custom form style implementation.

## See Also

### Creating custom form styles

- [`makeBody(configuration:)`](makebody(configuration_)~f7928d.md) — Creates a view that represents the body of a form.
- [`Body`](body.md) — A view that represents the appearance and interaction of a form.
