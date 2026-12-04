---
title: "init(_:)"
path: /documentation/appintents/intentdialog/init(_:)
url: https://developer.apple.com/documentation/appintents/intentdialog/init(_:)
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(_:)

*Initializer*

The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init(_ string: LocalizedStringResource)
```

## Discussion

Parameters:

- string: a standalone message that fully describes the output

## See Also

### Creating a dialog

- [`init(full:supporting:)`](init(full_supporting_)~8719e5.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.
- [`init(full:systemImageName:)`](init(full_systemimagename_)~8dc358.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.
- [`init(full:supporting:systemImageName:)`](init(full_supporting_systemimagename_)~8ed28c.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.
