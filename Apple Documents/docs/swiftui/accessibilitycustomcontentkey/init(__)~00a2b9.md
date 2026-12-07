---
title: "init(_:)"
path: /documentation/swiftui/accessibilitycustomcontentkey/init(_:)
url: https://developer.apple.com/documentation/swiftui/accessibilitycustomcontentkey/init(_:)
kind: init
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(_:)

*Initializer*

Create an `AccessibilityCustomContentKey` with the specified label.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(_ label: LocalizedStringResource)
```

## Parameters

- `label`: Localized text describing to the user what is contained in this additional information entry. For example: “orientation”. This will also be used as the identifier.

## See Also

### Creating a key

- [`init(_:id:)`](init(__id_)~ef8072.md) — Create an `AccessibilityCustomContentKey` with the specified label and identifier.
