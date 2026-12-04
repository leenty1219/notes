---
title: "CMVideoFormatDescriptionGetH264ParameterSetAtIndex(_:parameterSetIndex:parameterSetPointerOut:parameterSetSizeOut:parameterSetCountOut:nalUnitHeaderLengthOut:)"
path: /documentation/coremedia/cmvideoformatdescriptiongeth264parametersetatindex(_:parametersetindex:parametersetpointerout:parametersetsizeout:parametersetcountout:nalunitheaderlengthout:)
url: https://developer.apple.com/documentation/coremedia/cmvideoformatdescriptiongeth264parametersetatindex(_:parametersetindex:parametersetpointerout:parametersetsizeout:parametersetcountout:nalunitheaderlengthout:)
kind: func
module: Core Media
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMVideoFormatDescriptionGetH264ParameterSetAtIndex(_:parameterSetIndex:parameterSetPointerOut:parameterSetSizeOut:parameterSetCountOut:nalUnitHeaderLengthOut:)

*Function*

Returns a parameter set that an H.264 format description contains.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMVideoFormatDescriptionGetH264ParameterSetAtIndex(_ videoDesc: CMFormatDescription, parameterSetIndex: Int, parameterSetPointerOut: UnsafeMutablePointer<UnsafePointer<UInt8>?>?, parameterSetSizeOut: UnsafeMutablePointer<Int>?, parameterSetCountOut: UnsafeMutablePointer<Int>?, nalUnitHeaderLengthOut NALUnitHeaderLengthOut: UnsafeMutablePointer<Int32>?) -> OSStatus
```

## Parameters

- `videoDesc`: The format description being interrogated.
- `parameterSetIndex`: Index of the parameter set to be returned in parameterSetPointerOut and parameterSetSizeOut. This parameter is ignored if both parameterSetPointerOut and parameterSetSizeOut are NULL.
- `parameterSetPointerOut`: Points to a pointer to receive the parameter set. Pass NULL if you do not want this information.
- `parameterSetSizeOut`: Points to a size_t to receive the size in bytes of the parameter set. Pass NULL if you do not want this information.
- `parameterSetCountOut`: Number of parameter sets in the AVC decoder configuration record contained in videoDesc. Pass NULL if you do not want this information.
- `NALUnitHeaderLengthOut`: Points to an int to receive the size, in bytes, of the NALUnitLength field in an AVC video sample or AVC parameter set sample. Pass NULL if you do not want this information.

## Discussion

This function parses the AVC decoder configuration record contained in a H.264 video format description and returns the parameter set NAL unit at the given index from it.Both parameterSetPointerOut and parameterSetSizeOut may be NULL, parameterSetCountOut will return the total number of parameter set NAL units contained in the AVC decoder configuration record.The parameter set NAL units returned will already have any emulation prevention bytes needed.The pointer returned in parameterSetPointerOut points to internal memory of videoDesc, and may only be accessed as long as a retain on videoDesc is held.

## See Also

### Working with Video Descriptions

- [`CMImageDescriptionFlavor`](cmimagedescriptionflavor.md) — Types that represent image format descriptions.
- [`CMVideoFormatDescriptionCreate(allocator:codecType:width:height:extensions:formatDescriptionOut:)`](cmvideoformatdescriptioncreate(allocator_codectype_width_height_extensions_formatdescriptionout_)~0a6a6e.md) — Creates a format description for a video media stream.
- [`CMVideoFormatDescriptionCreateForImageBuffer(allocator:imageBuffer:formatDescriptionOut:)`](cmvideoformatdescriptioncreateforimagebuffer(allocator_imagebuffer_formatdescriptionout_)~eba385.md) — Creates a format description for a video media stream by using an image buffer.
- [`CMVideoFormatDescriptionGetCleanAperture(_:originIsAtTopLeft:)`](cmvideoformatdescriptiongetcleanaperture(__originisattopleft_)~b96ee0.md) — Returns a rectangle that defines the portion of the encoded pixel dimensions that represent the image data that’s valid for displaying.
- [`CMVideoFormatDescriptionGetDimensions(_:)`](cmvideoformatdescriptiongetdimensions(__)~0da376.md) — Returns the video dimensions, in encoded pixels.
- [`CMVideoFormatDescriptionGetExtensionKeysCommonWithImageBuffers()`](cmvideoformatdescriptiongetextensionkeyscommonwithimagebuffers().md) — Returns an array of keys that you use for video format description extensions, image buffer attachments, and attributes.
- [`CMVideoFormatDescriptionGetPresentationDimensions(_:usePixelAspectRatio:useCleanAperture:)`](cmvideoformatdescriptiongetpresentationdimensions(__usepixelaspectratio_usecleanaperture_)~d85bc6.md) — Returns the dimensions after taking the pixel aspect ratio and clean aperture into account.
- [`CMVideoFormatDescriptionMatchesImageBuffer(_:imageBuffer:)`](cmvideoformatdescriptionmatchesimagebuffer(__imagebuffer_)~8e066a.md) — Returns a Boolean value that indicates whether a format description matches an image buffer.
- [`CMVideoFormatDescriptionCreateFromH264ParameterSets(allocator:parameterSetCount:parameterSetPointers:parameterSetSizes:nalUnitHeaderLength:formatDescriptionOut:)`](cmvideoformatdescriptioncreatefromh264parametersets(allocator_parametersetcount_parametersetpointers_parametersetsizes_n~39c7d6.md) — Creates a format description for a video media stream that the parameter set describes.
- [`CMVideoFormatDescriptionCreateFromHEVCParameterSets(allocator:parameterSetCount:parameterSetPointers:parameterSetSizes:nalUnitHeaderLength:extensions:formatDescriptionOut:)`](cmvideoformatdescriptioncreatefromhevcparametersets(allocator_parametersetcount_parametersetpointers_parametersetsizes_n~ec2079.md) — Creates a format description for a video media stream using HEVC (H.265) parameter set NAL units.
- [`CMVideoFormatDescriptionCopyAsBigEndianImageDescriptionBlockBuffer(allocator:videoFormatDescription:stringEncoding:flavor:blockBufferOut:)`](cmvideoformatdescriptioncopyasbigendianimagedescriptionblockbuffer(allocator_videoformatdescription_stringencoding_flavo~d4c29f.md) — Copies the contents of a video format description to a buffer in big-endian byte ordering.
- [`CMVideoFormatDescriptionCreateFromBigEndianImageDescriptionBlockBuffer(allocator:bigEndianImageDescriptionBlockBuffer:stringEncoding:flavor:formatDescriptionOut:)`](cmvideoformatdescriptioncreatefrombigendianimagedescriptionblockbuffer(allocator_bigendianimagedescriptionblockbuffer_st~84b6e0.md) — Creates a video format description from a big-endian image description inside a buffer.
- [`CMVideoFormatDescriptionCreateFromBigEndianImageDescriptionData(allocator:bigEndianImageDescriptionData:size:stringEncoding:flavor:formatDescriptionOut:)`](cmvideoformatdescriptioncreatefrombigendianimagedescriptiondata(allocator_bigendianimagedescriptiondata_size_stringencod~b9c0c0.md) — Creates a video format description from a big-endian image description structure.
- [`CMSwapBigEndianImageDescriptionToHost(_:_:)`](cmswapbigendianimagedescriptiontohost(____)~4b65c9.md) — Converts an image description data structure from big-endian to host-endian, in place.
- [`CMSwapHostEndianImageDescriptionToBig(_:_:)`](cmswaphostendianimagedescriptiontobig(____)~1aac58.md) — Converts an image description data structure from host-endian to big-endian, in place.
