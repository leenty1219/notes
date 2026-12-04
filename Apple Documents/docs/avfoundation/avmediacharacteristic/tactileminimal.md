---
title: "tactileMinimal"
path: /documentation/avfoundation/avmediacharacteristic/tactileminimal
url: https://developer.apple.com/documentation/avfoundation/avmediacharacteristic/tactileminimal
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# tactileMinimal

*Type Property*

A media characteristic that indicates that a track or media selection option includes haptic content.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static let tactileMinimal: AVMediaCharacteristic
```

## Discussion

The value of this characteristic is `public.haptics.minimal`. Query the [`hasMediaCharacteristic(_:)`](../avassettrack/hasmediacharacteristic(__)~a3f21a.md) method of [`AVAssetTrack`](../avassettrack.md) or the [`hasMediaCharacteristic(_:)`](../avmediaselectionoption/hasmediacharacteristic(__)~a3f21a.md) of [`AVMediaSelectionOption`](../avmediaselectionoption.md) to determine whether the media contains this characteristic.

> **Note**
>
>  A QuickTime movie or MPEG-4 file track contains this characteristic only when the author explicitly tags it that way.

## See Also

### Audible

- [`audible`](audible.md) — A media characteristic that indicates that a track or media selection option includes audible content.
- [`dubbedTranslation`](dubbedtranslation.md) — A media characteristic that indicates that a track or media selection option contains audio language or dialect translation of the original content.
- [`voiceOverTranslation`](voiceovertranslation.md) — A media characteristic that indicates that a track or media selection option contains a language translation and verbal interpretation of spoken dialog.
- [`enhancesSpeechIntelligibility`](enhancesspeechintelligibility.md) — A media characteristic that indicates a track or media selection option includes audio processed to enhance the intelligibility of speech.
- [`describesMusicAndSoundForAccessibility`](describesmusicandsoundforaccessibility.md) — A media characteristic that indicates that a track or media selection option includes legible content in the language of its specified locale.
