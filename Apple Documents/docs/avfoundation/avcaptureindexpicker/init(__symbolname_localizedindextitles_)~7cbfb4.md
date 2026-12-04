---
title: "init(_:symbolName:localizedIndexTitles:)"
path: /documentation/avfoundation/avcaptureindexpicker/init(_:symbolname:localizedindextitles:)
url: https://developer.apple.com/documentation/avfoundation/avcaptureindexpicker/init(_:symbolname:localizedindextitles:)
kind: init
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# init(_:symbolName:localizedIndexTitles:)

*Initializer*

Creates an object to select an index from a set of values.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
init(_ localizedTitle: String, symbolName: String, localizedIndexTitles: [String])
```

## Parameters

- `localizedTitle`: A localized title that describes the control’s action.
- `symbolName`: The name of an SF Symbol that represents the control.
- `localizedIndexTitles`: The titles to use for each index. The array must not be empty.

## Discussion

Create a picker with this initializer when you already have an array containing a title for each picked value.

## See Also

### Creating an index picker

- [`init(_:symbolName:numberOfIndexes:)`](init(__symbolname_numberofindexes_)~c2bf1b.md) — Creates a control to pick a value from the specified number of indexes.
- [`init(_:symbolName:numberOfIndexes:localizedTitleTransform:)`](init(__symbolname_numberofindexes_localizedtitletransform_)~704eb2.md) — Creates a control to pick a value from the specified number of indices.
