---
title: "makeBody(configuration:)"
path: /documentation/swiftui/datepickerstyle/makebody(configuration:)
url: https://developer.apple.com/documentation/swiftui/datepickerstyle/makebody(configuration:)
kind: method
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 10.0+"
---

# makeBody(configuration:)

*Instance Method*

Returns the appearance and interaction content for a `DatePicker`.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 10.0+

```swift
@ContentBuilder @MainActor @preconcurrency func makeBody(configuration: Self.Configuration) -> Self.Body
```

## Parameters

- `configuration`: The properties of the date picker.

## Discussion

The system calls this method for each [`DatePicker`](../datepicker.md) instance in a view hierarchy where this style is the current date picker style.

## See Also

### Creating custom date picker styles

- [`DatePickerStyleConfiguration`](../datepickerstyleconfiguration.md) — The properties of a `DatePicker`.
- [`DatePickerStyle.Configuration`](configuration.md) — A type alias for the properties of a `DatePicker`.
- [`Body`](body.md) — A view representing the appearance and interaction of a `DatePicker`.
