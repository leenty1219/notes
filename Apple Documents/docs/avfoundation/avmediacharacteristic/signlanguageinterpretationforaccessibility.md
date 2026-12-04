---
title: "signLanguageInterpretationForAccessibility"
path: /documentation/avfoundation/avmediacharacteristic/signlanguageinterpretationforaccessibility
url: https://developer.apple.com/documentation/avfoundation/avmediacharacteristic/signlanguageinterpretationforaccessibility
kind: property
module: AVFoundation
platforms: "iOS 27.2+, iPadOS 27.2+, Mac Catalyst 27.2+, macOS 27.2+, tvOS 27.2+, visionOS 27.2+, watchOS 27.2+"
---

# signLanguageInterpretationForAccessibility

*Type Property*

A media characteristic that indicates that a track or media selection option provides a sign language interpretation of the spoken dialog and other significant aspects of the presentation.

**Availability:** iOS 27.2+, iPadOS 27.2+, Mac Catalyst 27.2+, macOS 27.2+, tvOS 27.2+, visionOS 27.2+, watchOS 27.2+

```swift
static let signLanguageInterpretationForAccessibility: AVMediaCharacteristic
```

## Discussion

See -[AVAssetTrack hasMediaCharacteristic:] and -[AVMediaSelectionOption hasMediaCharacteristic:]. The value of this characteristic is @“public.accessibility.sign-language-interpretation”. Note for content authors: for QuickTime movie and .m4v files a media option is considered to have the characteristic AVMediaCharacteristicSignLanguageInterpretationForAccessibility only if it’s explicitly tagged with that characteristic. See the discussion of the tagging of tracks with media characteristics below.

Also see -[AVAssetTrack hasMediaCharacteristic:] and -[AVMediaSelectionOption hasMediaCharacteristic:].
