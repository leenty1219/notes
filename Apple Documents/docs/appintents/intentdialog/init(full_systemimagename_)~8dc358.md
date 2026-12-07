---
title: "init(full:systemImageName:)"
path: /documentation/appintents/intentdialog/init(full:systemimagename:)
url: https://developer.apple.com/documentation/appintents/intentdialog/init(full:systemimagename:)
kind: init
module: App Intents
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS, watchOS 10.2+"
---

# init(full:systemImageName:)

*Initializer*

The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS, watchOS 10.2+

```swift
init(full: LocalizedStringResource, systemImageName: String)
```

## Discussion

Parameters:

- full: a standalone message that fully describes the output
- systemImageName: an SF Symbol that may be be used to represent the result

## See Also

### Creating a dialog

- [`init(_:)`](init(__)~00a2b9.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.
- [`init(full:supporting:)`](init(full_supporting_)~8719e5.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.
- [`init(full:supporting:systemImageName:)`](init(full_supporting_systemimagename_)~8ed28c.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.
