---
title: "AVAudioSession.Category"
path: /documentation/avfaudio/avaudiosession/category-swift.struct
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/category-swift.struct
kind: struct
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.Category

*Structure*

Audio session category identifiers.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
struct Category
```

## Discussion

An audio session category defines a set of audio behaviors. Choose a category that most accurately describes the audio behavior you require.

### Supporting AirPlay

The playback-only categories ([`ambient`](category-swift.struct/ambient.md), [`soloAmbient`](category-swift.struct/soloambient.md), and [`playback`](category-swift.struct/playback.md)) support both the mirrored and nonmirrored variants of AirPlay.

The audio session category [`playAndRecord`](category-swift.struct/playandrecord.md) supports only the mirrored variant of AirPlay, while the [`record`](category-swift.struct/record.md) and [`multiRoute`](category-swift.struct/multiroute.md) categories don’t allow routing to AirPlay.

> **Important**
>
>  SharePlay and the Group Activities API only support audio sessions using the [`playback`](category-swift.struct/playback.md) category. Attempting to activate a session that uses an unsupported category results in an error.

## Topics

### Creating a category

- [`init(rawValue:)`](category-swift.struct/init(rawvalue_)~856649.md) — Creates a new instance with the raw value you specify.

### Getting standard categories

- [`ambient`](category-swift.struct/ambient.md) — The category for an app in which sound playback is nonprimary — that is, your app also works with the sound turned off.
- [`multiRoute`](category-swift.struct/multiroute.md) — The category for routing distinct streams of audio data to different output devices at the same time.
- [`playAndRecord`](category-swift.struct/playandrecord.md) — The category for recording (input) and playback (output) of audio, such as for a Voice over Internet Protocol (VoIP) app.
- [`playback`](category-swift.struct/playback.md) — The category for playing recorded music or other sounds that are central to the successful use of your app.
- [`record`](category-swift.struct/record.md) — The category for recording audio while also silencing playback audio.
- [`soloAmbient`](category-swift.struct/soloambient.md) — The default audio session category.
- [`audioProcessing`](category-swift.struct/audioprocessing.md) — The category for using an audio hardware codec or signal processor while not playing or recording audio. *(deprecated)*

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting the category configuration

- [`category`](category-swift.property.md) — The current audio session category.
- [`availableCategories`](availablecategories.md) — The audio session categories available on the current device.
- [`categoryOptions`](categoryoptions-swift.property.md) — The set of options associated with the current audio session category.
- [`AVAudioSession.CategoryOptions`](categoryoptions-swift.struct.md) — Constants that specify optional audio behaviors.
