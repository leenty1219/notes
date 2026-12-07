---
title: "dubbedTranslation"
path: /documentation/avfoundation/avmediacharacteristic/dubbedtranslation
url: https://developer.apple.com/documentation/avfoundation/avmediacharacteristic/dubbedtranslation
kind: property
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dubbedTranslation

*Type Property*

A media characteristic that indicates that a track or media selection option contains audio language or dialect translation of the original content.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let dubbedTranslation: AVMediaCharacteristic
```

## Discussion

The value of this characteristic is `public.translation.dubbed`.

For QuickTime movies and `.m4v` files, a media option has this characteristic only if the media’s author tags it that way.

## See Also

### Audible

- [`audible`](audible.md) — A media characteristic that indicates that a track or media selection option includes audible content.
- [`voiceOverTranslation`](voiceovertranslation.md) — A media characteristic that indicates that a track or media selection option contains a language translation and verbal interpretation of spoken dialog.
- [`enhancesSpeechIntelligibility`](enhancesspeechintelligibility.md) — A media characteristic that indicates a track or media selection option includes audio processed to enhance the intelligibility of speech.
- [`describesMusicAndSoundForAccessibility`](describesmusicandsoundforaccessibility.md) — A media characteristic that indicates that a track or media selection option includes legible content in the language of its specified locale.
- [`tactileMinimal`](tactileminimal.md) — A media characteristic that indicates that a track or media selection option includes haptic content.
