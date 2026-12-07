---
title: "languageCode"
path: /documentation/avfoundation/avpartialasyncproperty/languagecode
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/languagecode
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# languageCode

*Type Property*

The language code of the track.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var languageCode: AVAsyncProperty<Root, String?> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

The value is an ISO 639-2/T language code, or `nil` if the track doesn’t specify a language code.

## See Also

### Loading language support

- [`extendedLanguageTag`](extendedlanguagetag.md) — The language tag of the track.
