---
title: "DisclosureGroupStyleConfiguration"
path: /documentation/swiftui/disclosuregroupstyleconfiguration
url: https://developer.apple.com/documentation/swiftui/disclosuregroupstyleconfiguration
kind: struct
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# DisclosureGroupStyleConfiguration

*Structure*

The properties of a disclosure group instance.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
struct DisclosureGroupStyleConfiguration
```

## Topics

### Configuring the label

- [`label`](disclosuregroupstyleconfiguration/label-swift.property.md) — The label for the disclosure group.
- [`DisclosureGroupStyleConfiguration.Label`](disclosuregroupstyleconfiguration/label-swift.struct.md) — A type-erased label of a disclosure group.

### Configuring the content

- [`content`](disclosuregroupstyleconfiguration/content-swift.property.md) — The content of the disclosure group.
- [`DisclosureGroupStyleConfiguration.Content`](disclosuregroupstyleconfiguration/content-swift.struct.md) — A type-erased content of a disclosure group.

### Managing disclosure

- [`isExpanded`](disclosuregroupstyleconfiguration/isexpanded.md) — A binding to a Boolean that indicates whether the disclosure group is expanded.
- [`$isExpanded`](disclosuregroupstyleconfiguration/$isexpanded.md)

## See Also

### Creating custom disclosure group styles

- [`makeBody(configuration:)`](disclosuregroupstyle/makebody(configuration_)~f7928d.md) — Creates a view that represents the body of a disclosure group.
- [`DisclosureGroupStyle.Configuration`](disclosuregroupstyle/configuration.md) — The properties of a disclosure group instance.
- [`Body`](disclosuregroupstyle/body.md) — A view that represents the body of a disclosure group.
