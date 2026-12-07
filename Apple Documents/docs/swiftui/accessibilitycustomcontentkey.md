---
title: "AccessibilityCustomContentKey"
path: /documentation/swiftui/accessibilitycustomcontentkey
url: https://developer.apple.com/documentation/swiftui/accessibilitycustomcontentkey
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AccessibilityCustomContentKey

*Structure*

Key used to specify the identifier and label associated with an entry of additional accessibility information.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct AccessibilityCustomContentKey
```

## Overview

Use `AccessibilityCustomContentKey` and the associated modifiers taking this value as a parameter in order to simplify clearing or replacing entries of additional information that are manipulated from multiple places in your code.

## Topics

### Creating a key

- [`init(_:)`](accessibilitycustomcontentkey/init(__)~00a2b9.md) — Create an `AccessibilityCustomContentKey` with the specified label.
- [`init(_:id:)`](accessibilitycustomcontentkey/init(__id_)~ef8072.md) — Create an `AccessibilityCustomContentKey` with the specified label and identifier.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.

## See Also

### Adding custom descriptions

- [`accessibilityCustomContent(_:_:importance:)`](view/accessibilitycustomcontent(____importance_)~d22e9b.md) — Add additional accessibility information to the view.
