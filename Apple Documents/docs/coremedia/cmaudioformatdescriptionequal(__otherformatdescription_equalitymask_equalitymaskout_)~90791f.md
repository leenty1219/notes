---
title: "CMAudioFormatDescriptionEqual(_:otherFormatDescription:equalityMask:equalityMaskOut:)"
path: /documentation/coremedia/cmaudioformatdescriptionequal(_:otherformatdescription:equalitymask:equalitymaskout:)
url: https://developer.apple.com/documentation/coremedia/cmaudioformatdescriptionequal(_:otherformatdescription:equalitymask:equalitymaskout:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMAudioFormatDescriptionEqual(_:otherFormatDescription:equalityMask:equalityMaskOut:)

*Function*

Returns a Boolean value that indicates whether the two audio format descriptions are equal.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMAudioFormatDescriptionEqual(_ formatDescription: CMAudioFormatDescription, otherFormatDescription: CMAudioFormatDescription, equalityMask: CMAudioFormatDescriptionMask, equalityMaskOut: UnsafeMutablePointer<CMAudioFormatDescriptionMask>?) -> Bool
```

## Parameters

- `formatDescription`: The `CMAudioFormatDescription` being compared.
- `otherFormatDescription`: The `CMAudioFormatDescription` to which it is being compared.
- `equalityMask`: Mask specifying which parts of the descriptions to compare.
- `equalityMaskOut`: Pointer to variable that will be written with the results that represent the parts that are equal. Can be `nil`.

## Return Value

The result of the comparison.  True if all parts in which the caller is interested are equal. False if any of the parts in which the caller is interested are not equal.

## Discussion

Bits in `equalityMask` specify the caller’s interest in the equality of various parts of the descriptions. Bits set and returned in `equalityMaskOut` represent the subset of those parts that are equal. If there is any sort of error that prevents the comparison from occurring, false will be returned, and all bits in `equalityMaskOut` will be cleared. If you pass [`kCMAudioFormatDescriptionMask_All`](kcmaudioformatdescriptionmask_all.md) in equalityMask, and `nil` for `equalityMaskOut`, this function is equivalent to `CFEqual(formatDescription, otherFormatDescription)`.

## See Also

### Working with Audio Descriptions

- [`CMSoundDescriptionFlavor`](cmsounddescriptionflavor.md) — Types that represent sound format descriptions.
- [`CMAudioFormatDescriptionCreateSummary(allocator:formatDescriptionArray:flags:formatDescriptionOut:)`](cmaudioformatdescriptioncreatesummary(allocator_formatdescriptionarray_flags_formatdescriptionout_)~1cf02f.md) — Creates a summary audio format description from an array of descriptions.
- [`CMAudioFormatDescriptionCreate(allocator:asbd:layoutSize:layout:magicCookieSize:magicCookie:extensions:formatDescriptionOut:)`](cmaudioformatdescriptioncreate(allocator_asbd_layoutsize_layout_magiccookiesize_magiccookie_extensions_formatdescription~1d1135.md) — Creates a format description for an audio media stream.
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
