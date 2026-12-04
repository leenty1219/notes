---
title: "format(_:)"
path: /documentation/foundation/listformatstyle/format(_:)
url: https://developer.apple.com/documentation/foundation/listformatstyle/format(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# format(_:)

*Instance Method*

Creates a locale-aware string representation of the value.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func format(_ value: Base) -> String
```

## Parameters

- `value`: The sequence of elements to format.

## Return Value

A string representation of the provided sequence.

## Discussion

The [`format(_:)`](format(__)~201f7f.md) instance method generates a string from the provided sequence. Once you create a style, you can use it to format similar sequences multiple times. For example:

```swift
let percentStyle = ListFormatStyle<IntegerFormatStyle.Percent, [Int]>(memberStyle: .percent)
percentStyle.format([92, 98]) // 92% and 98%
percentStyle.format([67, 72, 99]) // 67%, 72%, and 99%
```
