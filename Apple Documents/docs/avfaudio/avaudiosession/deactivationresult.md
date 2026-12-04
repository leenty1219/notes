---
title: "AVAudioSession.DeactivationResult"
path: /documentation/avfaudio/avaudiosession/deactivationresult
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/deactivationresult
kind: enum
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AVAudioSession.DeactivationResult

*Enumeration*

Type-safe representation of audio session deactivation results.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum DeactivationResult
```

## Mentioned in

- [Handling audio interruptions](../handling-audio-interruptions.md)

## Overview

This enum provides a Swift-idiomatic way to handle deactivation scenarios with associated values, ensuring impossible states are prevented at compile time.

## Topics

### Getting the deactivation result

- [`AVAudioSession.DeactivationResult.appDeactivated`](deactivationresult/appdeactivated.md) — Session was successfully deactivated by the app.
- [`AVAudioSession.DeactivationResult.systemInterruption(_:)`](deactivationresult/systeminterruption(__)~e22eb4.md) — Session was deactivated due to a system interruption.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling activation messages

- [`AVAudioSession.DidBecomeActiveMessage`](didbecomeactivemessage.md)
- [`AVAudioSession.DidBecomeInactiveMessage`](didbecomeinactivemessage.md)
- [`AVAudioSession.ResumptionRecommendationMessage`](resumptionrecommendationmessage.md)
