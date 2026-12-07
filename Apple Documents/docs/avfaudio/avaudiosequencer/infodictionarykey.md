---
title: "AVAudioSequencer.InfoDictionaryKey"
path: /documentation/avfaudio/avaudiosequencer/infodictionarykey
url: https://developer.apple.com/documentation/avfaudio/avaudiosequencer/infodictionarykey
kind: struct
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVAudioSequencer.InfoDictionaryKey

*Structure*

Constants that defines metadata keys for a sequencer.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
struct InfoDictionaryKey
```

## Topics

### Creating a dictionary key

- [`init(rawValue:)`](infodictionarykey/init(rawvalue_)~856649.md) — Creates a new instance with the raw value you specify.

### Getting album details

- [`album`](infodictionarykey/album.md) — A key that represents the album.
- [`artist`](infodictionarykey/artist.md) — A key that represents the artist.
- [`comments`](infodictionarykey/comments.md) — A key that represents the comments.
- [`composer`](infodictionarykey/composer.md) — A key that represents the composer.
- [`copyright`](infodictionarykey/copyright.md) — A key that represents the copyright statement.
- [`genre`](infodictionarykey/genre.md) — A key that represents the genre.
- [`lyricist`](infodictionarykey/lyricist.md) — A key that represents the lyricist.
- [`title`](infodictionarykey/title.md) — A key that represents the title.
- [`trackNumber`](infodictionarykey/tracknumber.md) — A key that represents the track number.
- [`subTitle`](infodictionarykey/subtitle.md) — A key that represents the subtitle.
- [`year`](infodictionarykey/year.md) — A key that represents the year.

### Getting the duration and time

- [`approximateDurationInSeconds`](infodictionarykey/approximatedurationinseconds.md) — A key that represents the approximate duration.
- [`timeSignature`](infodictionarykey/timesignature.md) — A key that represents the time signature.
- [`tempo`](infodictionarykey/tempo.md) — A key that represents the tempo.

### Getting the recording date

- [`recordedDate`](infodictionarykey/recordeddate.md) — A key that represents the date of the recording.

### Getting encoding information

- [`encodingApplication`](infodictionarykey/encodingapplication.md) — A key that represents the encoding application.
- [`sourceEncoder`](infodictionarykey/sourceencoder.md) — A key that represents the encoder the source uses.
- [`nominalBitRate`](infodictionarykey/nominalbitrate.md) — A key that represents the nominal bit rate.
- [`sourceBitDepth`](infodictionarykey/sourcebitdepth.md) — A key that represents the bit depth of the source.
- [`keySignature`](infodictionarykey/keysignature.md) — A key that represents the key signature.

### Getting the channel layout

- [`channelLayout`](infodictionarykey/channellayout.md) — A key that represents the channel layout.

### Getting the recording code

- [`ISRC`](infodictionarykey/isrc.md) — A key that represents the international standard recording code.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting sequence properties

- [`isPlaying`](isplaying.md) — A Boolean value that indicates whether the sequencer’s player is in a playing state.
- [`rate`](rate.md) — The playback rate of the sequencer’s player.
- [`tracks`](tracks.md) — An array that contains all the tracks in the sequence.
- [`currentPositionInBeats`](currentpositioninbeats.md) — The current playback position, in beats.
- [`currentPositionInSeconds`](currentpositioninseconds.md) — The current playback position, in seconds.
- [`tempoTrack`](tempotrack.md) — The track that contains tempo information about the sequence.
- [`userInfo`](userinfo.md) — A dictionary that contains metadata from a sequence.
- [`data(withSMPTEResolution:error:)`](data(withsmpteresolution_error_)~95fcfe.md) — Gets a data object that contains the events from the sequence.
- [`AVMusicTimeStampEndOfTrack`](../avmusictimestampendoftrack.md) — A timestamp you use to access all events in a music track through a beat range.
