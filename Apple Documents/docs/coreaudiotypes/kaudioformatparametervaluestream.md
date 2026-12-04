---
title: "kAudioFormatParameterValueStream"
path: /documentation/coreaudiotypes/kaudioformatparametervaluestream
url: https://developer.apple.com/documentation/coreaudiotypes/kaudioformatparametervaluestream
kind: var
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# kAudioFormatParameterValueStream

*Global Variable*

A key that specifies the A side-chain of float 32 data that an audio unit provides for sending high-density parameter value control information, and uses no flags.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var kAudioFormatParameterValueStream: AudioFormatID { get }
```

## Discussion

An audio unit typically runs a parameter value stream at either:

- The sample rate of the audio unit’s audio data.
- An integer quotient such as a half or a third of the sample rate of the audio.

The [`mSampleRate`](audiostreambasicdescription/msamplerate.md) field in the [`AudioStreamBasicDescription`](audiostreambasicdescription.md) structure describes this relationship.

## See Also

### Format identifiers

- [`kAudioFormat60958AC3`](kaudioformat60958ac3.md) — A key that specifies the AC-3 codec, which provides data packaged for transport over an IEC 60958-compliant digital audio interface, and uses standard flags.
- [`kAudioFormatAC3`](kaudioformatac3.md) — A key that specifies the AC-3 codec, and uses no flags.
- [`kAudioFormatAES3`](kaudioformataes3.md) — A key that specifies the codec defined by the AES3-2003 standard, and uses no flags.
- [`kAudioFormatALaw`](kaudioformatalaw.md) — A key that specifies the A-law 2:1 codec, and uses no flags.
- [`kAudioFormatAMR`](kaudioformatamr.md) — A key that specifies the Adaptive Multi-Rate (AMR) narrow band speech codec, and uses no flags.
- [`kAudioFormatAMR_WB`](kaudioformatamr_wb.md) — A key that specifies the AMR Wideband speech codec, and uses no flags.
- [`kAudioFormatAppleIMA4`](kaudioformatappleima4.md) — A key that specifies Apple’s implementation of the IMA 4:1 ADPCM codec, and uses no flags.
- [`kAudioFormatAppleLossless`](kaudioformatapplelossless.md) — A key that specifies the Apple Lossless codec, and uses flags to indicate the bit depth of the source material.
- [`kAudioFormatAudible`](kaudioformataudible.md) — A key that specifies the codec for Audible audio books, and uses no flags.
- [`kAudioFormatDVIIntelIMA`](kaudioformatdviintelima.md) — A key that specifies the codec defined by DVI/Intel IMA ADPCM - ACM code 17, and uses no flags.
- [`kAudioFormatEnhancedAC3`](kaudioformatenhancedac3.md) — A key that specifies the Enhanced AC-3 codec, and uses no flags.
- [`kAudioFormatFLAC`](kaudioformatflac.md) — A key that specifies the Free Lossless Audio Codec (FLAC), and uses flags to indicate the bit depth of the source material.
- [`kAudioFormatLinearPCM`](kaudioformatlinearpcm.md) — A key that specifies the linear PCM codec, and uses the standard flags.
- [`kAudioFormatMACE3`](kaudioformatmace3.md) — A key that specifies the MACE 3:1 codec, and uses no flags.
- [`kAudioFormatMACE6`](kaudioformatmace6.md) — A key that specifies the MACE C:1 codec, and uses no flags.
