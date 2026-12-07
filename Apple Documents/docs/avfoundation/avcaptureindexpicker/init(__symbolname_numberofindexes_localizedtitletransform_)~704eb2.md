---
title: "init(_:symbolName:numberOfIndexes:localizedTitleTransform:)"
path: /documentation/avfoundation/avcaptureindexpicker/init(_:symbolname:numberofindexes:localizedtitletransform:)
url: https://developer.apple.com/documentation/avfoundation/avcaptureindexpicker/init(_:symbolname:numberofindexes:localizedtitletransform:)
kind: init
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# init(_:symbolName:numberOfIndexes:localizedTitleTransform:)

*Initializer*

Creates a control to pick a value from the specified number of indices.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
init(_ localizedTitle: String, symbolName: String, numberOfIndexes: Int, localizedTitleTransform: (Int) -> String)
```

## Parameters

- `localizedTitle`: A localized title that describes the picker’s action.
- `symbolName`: The name of the symbol from the SF Symbols library to use to represent this control.
- `numberOfIndexes`: The number of indexes to pick between. This value must be greater than `0`.
- `localizedTitleTransform`: A transformation from index to localized title.

## Discussion

Create a picker with this initializer if your app requires specifying a title for each value lazily.

## See Also

### Creating an index picker

- [`init(_:symbolName:numberOfIndexes:)`](init(__symbolname_numberofindexes_)~c2bf1b.md) — Creates a control to pick a value from the specified number of indexes.
- [`init(_:symbolName:localizedIndexTitles:)`](init(__symbolname_localizedindextitles_)~7cbfb4.md) — Creates an object to select an index from a set of values.
