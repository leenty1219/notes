---
title: "kLinearPCMFormatFlagsSampleFractionShift"
path: /documentation/coreaudiotypes/klinearpcmformatflagssamplefractionshift
url: https://developer.apple.com/documentation/coreaudiotypes/klinearpcmformatflagssamplefractionshift
kind: var
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# kLinearPCMFormatFlagsSampleFractionShift

*Global Variable*

A flag that indicates the bit position of the PCM flag’s 6-bit bitfield.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var kLinearPCMFormatFlagsSampleFractionShift: AudioFormatFlags { get }
```

## Discussion

The linear PCM flags contain a 6-bit bitfield that indicates to interpret an integer format as fixed point. The value indicates the number of bits used to represent the fractional portion of each sample value. This constant indicates the bit position (counting from the right) of the bitfield in [`mFormatFlags`](audiostreambasicdescription/mformatflags.md).

## See Also

### Format flags

- [`kAppleLosslessFormatFlag_16BitSourceData`](kapplelosslessformatflag_16bitsourcedata.md) — A flag that indicates Apple Lossless data sourced from 16-bit native endian signed integer data.
- [`kAppleLosslessFormatFlag_20BitSourceData`](kapplelosslessformatflag_20bitsourcedata.md) — A flag that indicates Apple Lossless data sourced from 20-bit native endian signed integer data aligned high in 24 bits.
- [`kAppleLosslessFormatFlag_24BitSourceData`](kapplelosslessformatflag_24bitsourcedata.md) — A flag that indicates Apple Lossless data sourced from 24-bit native endian signed integer data.
- [`kAppleLosslessFormatFlag_32BitSourceData`](kapplelosslessformatflag_32bitsourcedata.md) — A flag that indicates Apple Lossless data sourced from 32-bit native endian signed integer data.
- [`kAudioFormatFlagIsAlignedHigh`](kaudioformatflagisalignedhigh.md) — A flag that indicates whether placement of the sample bits is with the high or low bits of the channel.
- [`kAudioFormatFlagIsBigEndian`](kaudioformatflagisbigendian.md) — A flag that indicates whether the format is big or little endian.
- [`kAudioFormatFlagIsFloat`](kaudioformatflagisfloat.md) — A flag that indicates whether the format is floating point or integer.
- [`kAudioFormatFlagIsNonInterleaved`](kaudioformatflagisnoninterleaved.md) — A flag that indicates whether the samples for each channel or frame are continguously located, and whether the layout of the channels or frames is end-to-end.
- [`kAudioFormatFlagIsNonMixable`](kaudioformatflagisnonmixable.md) — A flag that indicates the format is nonmixable.
- [`kAudioFormatFlagIsPacked`](kaudioformatflagispacked.md) — A flag that indicates whether placement of the sample bits occupy the entire available bits of the channel.
- [`kAudioFormatFlagIsSignedInteger`](kaudioformatflagissignedinteger.md) — A flag that indicates whether the format is signed or unsigned integer.
- [`kAudioFormatFlagsAreAllClear`](kaudioformatflagsareallclear.md) — A flag that indicates whether all the flags are clear.
- [`kAudioFormatFlagsNativeEndian`](kaudioformatflagsnativeendian.md) — A flag that specifies whether the format is big endian, depending on the endianness of the processor at build time.
- [`kAudioFormatFlagsNativeFloatPacked`](kaudioformatflagsnativefloatpacked.md) — The flags for the canonical format of fully packed, native endian floating-point data.
- [`kLinearPCMFormatFlagIsAlignedHigh`](klinearpcmformatflagisalignedhigh.md) — A flag that indicates whether placement of the sample bits is with the high or low bits of the channel.
