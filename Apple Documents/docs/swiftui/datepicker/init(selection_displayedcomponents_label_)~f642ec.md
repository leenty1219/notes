---
title: "init(selection:displayedComponents:label:)"
path: /documentation/swiftui/datepicker/init(selection:displayedcomponents:label:)
url: https://developer.apple.com/documentation/swiftui/datepicker/init(selection:displayedcomponents:label:)
kind: init
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+"
---

# init(selection:displayedComponents:label:)

*Initializer*

Creates an instance that selects a `Date` with an unbounded range.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+

```swift
nonisolated init(selection: Binding<Date>, displayedComponents: DatePicker<Label>.Components = [.hourAndMinute, .date], @ContentBuilder label: () -> Label)
```

## Parameters

- `selection`: The date value being displayed and selected.
- `displayedComponents`: The date components that user is able to view and edit. Defaults to `[.hourAndMinute, .date]`. On watchOS, if `.hourAndMinute` or `.hourMinuteAndSecond` are included with `.date`, only `.date` is displayed.
- `label`: A view that describes the use of the date.

## See Also

### Creating a date picker for any date

- [`init(_:selection:displayedComponents:)`](init(__selection_displayedcomponents_)~d970f2.md) — Creates an instance that selects a `Date` with an unbounded range.
