---
title: "describesMusicAndSoundForAccessibility"
path: /documentation/avfoundation/avmediacharacteristic/describesmusicandsoundforaccessibility
url: https://developer.apple.com/documentation/avfoundation/avmediacharacteristic/describesmusicandsoundforaccessibility
kind: property
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# describesMusicAndSoundForAccessibility

*Type Property*

A media characteristic that indicates that a track or media selection option includes legible content in the language of its specified locale.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
static let describesMusicAndSoundForAccessibility: AVMediaCharacteristic
```

## Discussion

Legible media options may include transcriptions of spoken dialog and descriptions of music and sound effects.

The value of this characteristic is `public.accessibility.describes-music-and-sound`.

For QuickTime movies and `.m4v` files, a media option has this characteristic only if the media’s author tags it that way.

## See Also

### Audible

- [`audible`](audible.md) — A media characteristic that indicates that a track or media selection option includes audible content.
- [`dubbedTranslation`](dubbedtranslation.md) — A media characteristic that indicates that a track or media selection option contains audio language or dialect translation of the original content.
- [`voiceOverTranslation`](voiceovertranslation.md) — A media characteristic that indicates that a track or media selection option contains a language translation and verbal interpretation of spoken dialog.
- [`enhancesSpeechIntelligibility`](enhancesspeechintelligibility.md) — A media characteristic that indicates a track or media selection option includes audio processed to enhance the intelligibility of speech.
- [`tactileMinimal`](tactileminimal.md) — A media characteristic that indicates that a track or media selection option includes haptic content.
