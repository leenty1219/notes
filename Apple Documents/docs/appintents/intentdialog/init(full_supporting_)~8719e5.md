---
title: "init(full:supporting:)"
path: /documentation/appintents/intentdialog/init(full:supporting:)
url: https://developer.apple.com/documentation/appintents/intentdialog/init(full:supporting:)
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(full:supporting:)

*Initializer*

The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init(full: LocalizedStringResource, supporting: LocalizedStringResource)
```

## Discussion

Parameters:

- full: a standalone message that fully describes the output
- supporting: a message that may be used in conjunction with visual output

## See Also

### Creating a dialog

- [`init(_:)`](init(__)~00a2b9.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.
- [`init(full:systemImageName:)`](init(full_systemimagename_)~8dc358.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.
- [`init(full:supporting:systemImageName:)`](init(full_supporting_systemimagename_)~8ed28c.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.
