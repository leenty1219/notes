---
title: "CMAudioFormatDescriptionGetFormatList(_:sizeOut:)"
path: /documentation/coremedia/cmaudioformatdescriptiongetformatlist(_:sizeout:)
url: https://developer.apple.com/documentation/coremedia/cmaudioformatdescriptiongetformatlist(_:sizeout:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMAudioFormatDescriptionGetFormatList(_:sizeOut:)

*Function*

Returns a read-only pointer to, and size of, the array of audio format list item structures in an audio format description.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMAudioFormatDescriptionGetFormatList(_ desc: CMAudioFormatDescription, sizeOut: UnsafeMutablePointer<Int>?) -> UnsafePointer<AudioFormatListItem>?
```

## Parameters

- `desc`: `CMFormatDescription` being interrogated.
- `sizeOut`: Pointer to variable that will be written with the size of the `formatList`.

## Return Value

A read-only pointer to the array of `AudioFormatListItem` structs inside the audio format description.

## Discussion

This property is analogous to `kAudioFormatProperty_FormatList` and follows its conventions. Namely, the API returns formats in order from the most to least useful, with channel count taking the highest precedence followed by sample rate. This API is specific to audio format descriptions, and returns `NULL` if called with a non-audio format description.

## See Also

### Working with Audio Descriptions

- [`CMSoundDescriptionFlavor`](cmsounddescriptionflavor.md) — Types that represent sound format descriptions.
- [`CMAudioFormatDescriptionCreateSummary(allocator:formatDescriptionArray:flags:formatDescriptionOut:)`](cmaudioformatdescriptioncreatesummary(allocator_formatdescriptionarray_flags_formatdescriptionout_)~1cf02f.md) — Creates a summary audio format description from an array of descriptions.
- [`CMAudioFormatDescriptionCreate(allocator:asbd:layoutSize:layout:magicCookieSize:magicCookie:extensions:formatDescriptionOut:)`](cmaudioformatdescriptioncreate(allocator_asbd_layoutsize_layout_magiccookiesize_magiccookie_extensions_formatdescription~1d1135.md) — Creates a format description for an audio media stream.
- [`CMAudioFormatDescriptionEqual(_:otherFormatDescription:equalityMask:equalityMaskOut:)`](cmaudioformatdescriptionequal(__otherformatdescription_equalitymask_equalitymaskout_)~90791f.md) — Returns a Boolean value that indicates whether the two audio format descriptions are equal.
- [`CMAudioFormatDescriptionGetChannelLayout(_:sizeOut:)`](cmaudioformatdescriptiongetchannellayout(__sizeout_)~020908.md) — Returns a read-only pointer to, and the size of, the audio channel layout inside an audio format description.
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
