---
title: "init(preferredLanguages:preferredMediaCharacteristics:)"
path: /documentation/avfoundation/avplayermediaselectioncriteria/init(preferredlanguages:preferredmediacharacteristics:)
url: https://developer.apple.com/documentation/avfoundation/avplayermediaselectioncriteria/init(preferredlanguages:preferredmediacharacteristics:)
kind: init
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# init(preferredLanguages:preferredMediaCharacteristics:)

*Initializer*

Creates media selection criteria with the preferred languages and media characteristics.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
init(preferredLanguages: [String]?, preferredMediaCharacteristics: [AVMediaCharacteristic]?)
```

## Parameters

- `preferredLanguages`: An array of language identifier strings, in order of preference. This value may be `nil`.
- `preferredMediaCharacteristics`: An array of media characteristics, in order of preference. This value may be `nil`.

## See Also

### Creating media selection criteria

- [`init(principalMediaCharacteristics:preferredLanguages:preferredMediaCharacteristics:)`](init(principalmediacharacteristics_preferredlanguages_preferredmediacharacteristics_)~118957.md) — Creates media selection criteria with the principal media characteristics, and preferred languages and media characteristics.
