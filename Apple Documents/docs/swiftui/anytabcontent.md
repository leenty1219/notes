---
title: "AnyTabContent"
path: /documentation/swiftui/anytabcontent
url: https://developer.apple.com/documentation/swiftui/anytabcontent
kind: struct
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AnyTabContent

*Structure*

Type erased tab content.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated struct AnyTabContent<SelectionValue> where SelectionValue : Hashable
```

## Topics

### Initializers

- [`init(_:)`](anytabcontent/init(__)~00a2b9.md) — Create an instance that type-erases `tabContent`.

## Relationships

### Conforms To

- [`TabContent`](tabcontent.md) — A type that provides content for programmatically selectable tabs in a tab view.

## See Also

### Configuring a tab

- [`sectionActions(content:)`](view/sectionactions(content_)~ce5488.md) — Adds custom actions to a section.
- [`TabPlacement`](tabplacement.md) — A place that a tab can appear.
- [`TabContentBuilder`](tabcontentbuilder.md) — A result builder that constructs tabs for a tab view that supports programmatic selection. This builder requires that all tabs in the tab view have the same selection type.
- [`TabContent`](tabcontent.md) — A type that provides content for programmatically selectable tabs in a tab view.
