---
title: "CMVideoFormatDescriptionMatchesImageBuffer(_:imageBuffer:)"
path: /documentation/coremedia/cmvideoformatdescriptionmatchesimagebuffer(_:imagebuffer:)
url: https://developer.apple.com/documentation/coremedia/cmvideoformatdescriptionmatchesimagebuffer(_:imagebuffer:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMVideoFormatDescriptionMatchesImageBuffer(_:imageBuffer:)

*Function*

Returns a Boolean value that indicates whether a format description matches an image buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMVideoFormatDescriptionMatchesImageBuffer(_ desc: CMVideoFormatDescription, imageBuffer: CVImageBuffer) -> Bool
```

## Parameters

- `desc`: CMVideoFormatDescription to validate.
- `imageBuffer`: Image buffer to validate against.

## Return Value

A Boolean indicating whether the format description matches the image buffer.

## Discussion

This function uses the keys returned by `CMVideoFormatDescriptionGetExtensionKeysCommonWithImageBuffers` to compare the extensions of the given format description to the attachments of the given image buffer (if an attachment is absent in either it must be absent in both). It also checks `kCMFormatDescriptionExtension_BytesPerRow` against `CVPixelBufferGetBytesPerRow`, if applicable.

## See Also

### Working with Video Descriptions

- [`CMImageDescriptionFlavor`](cmimagedescriptionflavor.md) — Types that represent image format descriptions.
- [`CMVideoFormatDescriptionCreate(allocator:codecType:width:height:extensions:formatDescriptionOut:)`](cmvideoformatdescriptioncreate(allocator_codectype_width_height_extensions_formatdescriptionout_)~0a6a6e.md) — Creates a format description for a video media stream.
- [`CMVideoFormatDescriptionCreateForImageBuffer(allocator:imageBuffer:formatDescriptionOut:)`](cmvideoformatdescriptioncreateforimagebuffer(allocator_imagebuffer_formatdescriptionout_)~eba385.md) — Creates a format description for a video media stream by using an image buffer.
- [`CMVideoFormatDescriptionGetCleanAperture(_:originIsAtTopLeft:)`](cmvideoformatdescriptiongetcleanaperture(__originisattopleft_)~b96ee0.md) — Returns a rectangle that defines the portion of the encoded pixel dimensions that represent the image data that’s valid for displaying.
- [`CMVideoFormatDescriptionGetDimensions(_:)`](cmvideoformatdescriptiongetdimensions(__)~0da376.md) — Returns the video dimensions, in encoded pixels.
- [`CMVideoFormatDescriptionGetExtensionKeysCommonWithImageBuffers()`](cmvideoformatdescriptiongetextensionkeyscommonwithimagebuffers().md) — Returns an array of keys that you use for video format description extensions, image buffer attachments, and attributes.
- [`CMVideoFormatDescriptionGetPresentationDimensions(_:usePixelAspectRatio:useCleanAperture:)`](cmvideoformatdescriptiongetpresentationdimensions(__usepixelaspectratio_usecleanaperture_)~d85bc6.md) — Returns the dimensions after taking the pixel aspect ratio and clean aperture into account.
- [`CMVideoFormatDescriptionCreateFromH264ParameterSets(allocator:parameterSetCount:parameterSetPointers:parameterSetSizes:nalUnitHeaderLength:formatDescriptionOut:)`](cmvideoformatdescriptioncreatefromh264parametersets(allocator_parametersetcount_parametersetpointers_parametersetsizes_n~39c7d6.md) — Creates a format description for a video media stream that the parameter set describes.
- [`CMVideoFormatDescriptionCreateFromHEVCParameterSets(allocator:parameterSetCount:parameterSetPointers:parameterSetSizes:nalUnitHeaderLength:extensions:formatDescriptionOut:)`](cmvideoformatdescriptioncreatefromhevcparametersets(allocator_parametersetcount_parametersetpointers_parametersetsizes_n~ec2079.md) — Creates a format description for a video media stream using HEVC (H.265) parameter set NAL units.
- [`CMVideoFormatDescriptionGetH264ParameterSetAtIndex(_:parameterSetIndex:parameterSetPointerOut:parameterSetSizeOut:parameterSetCountOut:nalUnitHeaderLengthOut:)`](cmvideoformatdescriptiongeth264parametersetatindex(__parametersetindex_parametersetpointerout_parametersetsizeout_parame~e0e0f7.md) — Returns a parameter set that an H.264 format description contains.
- [`CMVideoFormatDescriptionCopyAsBigEndianImageDescriptionBlockBuffer(allocator:videoFormatDescription:stringEncoding:flavor:blockBufferOut:)`](cmvideoformatdescriptioncopyasbigendianimagedescriptionblockbuffer(allocator_videoformatdescription_stringencoding_flavo~d4c29f.md) — Copies the contents of a video format description to a buffer in big-endian byte ordering.
- [`CMVideoFormatDescriptionCreateFromBigEndianImageDescriptionBlockBuffer(allocator:bigEndianImageDescriptionBlockBuffer:stringEncoding:flavor:formatDescriptionOut:)`](cmvideoformatdescriptioncreatefrombigendianimagedescriptionblockbuffer(allocator_bigendianimagedescriptionblockbuffer_st~84b6e0.md) — Creates a video format description from a big-endian image description inside a buffer.
- [`CMVideoFormatDescriptionCreateFromBigEndianImageDescriptionData(allocator:bigEndianImageDescriptionData:size:stringEncoding:flavor:formatDescriptionOut:)`](cmvideoformatdescriptioncreatefrombigendianimagedescriptiondata(allocator_bigendianimagedescriptiondata_size_stringencod~b9c0c0.md) — Creates a video format description from a big-endian image description structure.
- [`CMSwapBigEndianImageDescriptionToHost(_:_:)`](cmswapbigendianimagedescriptiontohost(____)~4b65c9.md) — Converts an image description data structure from big-endian to host-endian, in place.
- [`CMSwapHostEndianImageDescriptionToBig(_:_:)`](cmswaphostendianimagedescriptiontobig(____)~1aac58.md) — Converts an image description data structure from host-endian to big-endian, in place.
