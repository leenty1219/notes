---
title: "format(_:)"
path: /documentation/foundation/date/intervalformatstyle/format(_:)
url: https://developer.apple.com/documentation/foundation/date/intervalformatstyle/format(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# format(_:)

*Instance Method*

Creates a locale-aware string representation from a relative date value.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func format(_ v: Range<Date>) -> String
```

## Parameters

- `v`: The date range to format.

## Return Value

A string representation of the date range.

## Discussion

The [`format(_:)`](../relativeformatstyle/format(__)~201f7f.md) instance method generates a string from the provided relative date. After you create a style, you can use it to format dates multiple times.

The following example applies a format style multiple times to produce string representations of relative dates:

```swift
if let pastWeek = Calendar.current.date(byAdding: .day, value: -7, to: Date()) {
    if let pastDay = Calendar.current.date(byAdding: .day, value: -1, to: Date()) {

        let formatStyle = Date.RelativeFormatStyle(
            presentation: .named,
            unitsStyle: .spellOut,
            locale: Locale(identifier: "en_GB"),
            calendar: Calendar.current,
            capitalizationContext: .beginningOfSentence)
        
        formatStyle.format(pastDay) // "Yesterday"
        formatStyle.format(pastWeek) // "Last week"
    }
}

```
