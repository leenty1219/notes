---
title: "CMAudioFormatDescriptionCreateSummary(allocator:formatDescriptionArray:flags:formatDescriptionOut:)"
path: /documentation/coremedia/cmaudioformatdescriptioncreatesummary(allocator:formatdescriptionarray:flags:formatdescriptionout:)
url: https://developer.apple.com/documentation/coremedia/cmaudioformatdescriptioncreatesummary(allocator:formatdescriptionarray:flags:formatdescriptionout:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMAudioFormatDescriptionCreateSummary(allocator:formatDescriptionArray:flags:formatDescriptionOut:)

*Function*

Creates a summary audio format description from an array of descriptions.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMAudioFormatDescriptionCreateSummary(allocator: CFAllocator?, formatDescriptionArray: CFArray, flags: UInt32, formatDescriptionOut: UnsafeMutablePointer<CMAudioFormatDescription?>) -> OSStatus
```

## Parameters

- `allocator`: The allocator to use. Pass `kCFAllocatorDefault` or `NULL` to use the default allocator.
- `formatDescriptionArray`: The array of format descriptions to summarize.
- `flags`: Pass 0.
- `formatDescriptionOut`: On output, returns the newly created audio format description.

## Return Value

A result code.

## Discussion

To `kCFAllocatorDefault` or `NULL` to use the default allocator.

The summary format description will be canonical LPCM and deep enough in sample rate, channel layout and channel count to sensibly contain the result of decoding and mixing the constituent format descriptions.

## See Also

### Working with Audio Descriptions

- [`CMSoundDescriptionFlavor`](cmsounddescriptionflavor.md) — Types that represent sound format descriptions.
- [`CMAudioFormatDescriptionCreate(allocator:asbd:layoutSize:layout:magicCookieSize:magicCookie:extensions:formatDescriptionOut:)`](cmaudioformatdescriptioncreate(allocator_asbd_layoutsize_layout_magiccookiesize_magiccookie_extensions_formatdescription~1d1135.md) — Creates a format description for an audio media stream.
- [`CMAudioFormatDescriptionEqual(_:otherFormatDescription:equalityMask:equalityMaskOut:)`](cmaudioformatdescriptionequal(__otherformatdescription_equalitymask_equalitymaskout_)~90791f.md) — Returns a Boolean value that indicates whether the two audio format descriptions are equal.
- [`CMAudioFormatDescriptionGetChannelLayout(_:sizeOut:)`](cmaudioformatdescriptiongetchannellayout(__sizeout_)~020908.md) — Returns a read-only pointer to, and the size of, the audio channel layout inside an audio format description.
- [`CMAudioFormatDescriptionGetFormatList(_:sizeOut:)`](cmaudioformatdescriptiongetformatlist(__sizeout_)~efcd23.md) — Returns a read-only pointer to, and size of, the array of audio format list item structures in an audio format description.
- [`CMAudioFormatDescriptionGetMagicCookie(_:sizeOut:)`](cmaudioformatdescriptiongetmagiccookie(__sizeout_)~f3a35e.md) — Returns a read-only pointer to, and size of, the magic cookie in an audio format description.
- [`CMAudioFormatDescriptionGetMostCompatibleFormat(_:)`](cmaudioformatdescriptiongetmostcompatibleformat(__)~fb45a5.md) — Returns a read-only pointer to the appropriate audio format list item in an audio format description.
- [`CMAudioFormatDescriptionGetRichestDecodableFormat(_:)`](cmaudioformatdescriptiongetrichestdecodableformat(__)~fec92a.md) — Returns a read-only pointer to the appropriate audio format list item in an audio format description.
- [`CMAudioFormatDescriptionGetStreamBasicDescription(_:)`](cmaudioformatdescriptiongetstreambasicdescription(__)~43594a.md) — Returns a read-only pointer to the audio stream description in an audio format description.
- [`CMDoesBigEndianSoundDescriptionRequireLegacyCBRSampleTableLayout(_:flavor:)`](cmdoesbigendiansounddescriptionrequirelegacycbrsampletablelayout(__flavor_)~7c6a09.md) — Returns a Boolean value that indicates whether the sample tables need to use the legacy constant bit-rate encoding layout.
- [`CMSwapBigEndianSoundDescriptionToHost(_:_:)`](cmswapbigendiansounddescriptiontohost(____)~cbccac.md) — Converts a sound description data structure from big-endian to host-endian, in place.
- [`CMSwapHostEndianSoundDescriptionToBig(_:_:)`](cmswaphostendiansounddescriptiontobig(____)~9044e9.md) — Converts a sound description data structure from host-endian to big-endian, in place.
- [`CMAudioFormatDescriptionCreateFromBigEndianSoundDescriptionData(allocator:bigEndianSoundDescriptionData:size:flavor:formatDescriptionOut:)`](cmaudioformatdescriptioncreatefrombigendiansounddescriptiondata(allocator_bigendiansounddescriptiondata_size_flavor_form~01fbe0.md) — Creates an audio format description from a big-endian sound description data structure.
- [`CMAudioFormatDescriptionCreateFromBigEndianSoundDescriptionBlockBuffer(allocator:bigEndianSoundDescriptionBlockBuffer:flavor:formatDescriptionOut:)`](cmaudioformatdescriptioncreatefrombigendiansounddescriptionblockbuffer(allocator_bigendiansounddescriptionblockbuffer_fl~3b3e46.md) — Creates an audio format description from a big-endian sound description data structure in a buffer.
- [`CMAudioFormatDescriptionCopyAsBigEndianSoundDescriptionBlockBuffer(allocator:audioFormatDescription:flavor:blockBufferOut:)`](cmaudioformatdescriptioncopyasbigendiansounddescriptionblockbuffer(allocator_audioformatdescription_flavor_blockbufferou~acb378.md) — Copies the contents of an audio format description to a buffer in big-endian byte ordering.
