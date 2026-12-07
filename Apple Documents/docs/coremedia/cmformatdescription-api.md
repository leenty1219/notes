---
title: "CMFormatDescription"
path: /documentation/coremedia/cmformatdescription-api
url: https://developer.apple.com/documentation/coremedia/cmformatdescription-api
kind: collectionGroup
module: Core Media
---

# CMFormatDescription

*API Collection*

A media format descriptor that describes the samples in a sample buffer.

## Overview

`CMFormatDescriptions` are immutable Core Foundation objects that describe media data of various types, including audio, video, and muxed media data. There are two types of API: media-type-agnostic APIs (supported by all CMFormatDescriptions) and media-type-specific APIs. The media-type-agnostic APIs are prefixed with `CMFormatDescription`, and the media-type-specific APIs are prefixed with `CMAudioFormatDescription`, `CMVideoFormatDescription`, and so on.

## Topics

### Creating Format Descriptions

- [`CMFormatDescriptionCreate(allocator:mediaType:mediaSubType:extensions:formatDescriptionOut:)`](cmformatdescriptioncreate(allocator_mediatype_mediasubtype_extensions_formatdescriptionout_)~c4a102.md) — Creates a format description for general use.

### Comparing Format Descriptions

- [`CMFormatDescriptionEqual(_:otherFormatDescription:)`](cmformatdescriptionequal(__otherformatdescription_)~6e7a0e.md) — Returns a Boolean value that indicates whether two format descriptions are equal.
- [`CMFormatDescriptionEqualIgnoringExtensionKeys(_:otherFormatDescription:extensionKeysToIgnore:sampleDescriptionExtensionAtomKeysToIgnore:)`](cmformatdescriptionequalignoringextensionkeys(__otherformatdescription_extensionkeystoignore_sampledescriptionextensiona~40ebe3.md) — Returns a Boolean value that indicates whether two format descriptions are equal, ignoring differences in the extension keys you specify.

### Inspecting Format Descriptions

- [`CMFormatDescriptionGetMediaType(_:)`](cmformatdescriptiongetmediatype(__)~800942.md) — Returns the media type of a format description.
- [`CMFormatDescriptionGetMediaSubType(_:)`](cmformatdescriptiongetmediasubtype(__)~b7cad8.md) — Returns the media subtype of a format description.
- [`CMFormatDescriptionGetExtension(_:extensionKey:)`](cmformatdescriptiongetextension(__extensionkey_)~b4dd1d.md) — Returns an extension from the format description by using an extension key.
- [`CMFormatDescriptionGetExtensions(_:)`](cmformatdescriptiongetextensions(__)~147a61.md) — Returns all of the extensions for a format description.
- [`CMFormatDescriptionGetTypeID()`](cmformatdescriptiongettypeid().md) — Returns the Core Foundation type identifier that identifies format description objects.

### Working with Audio Descriptions

- [`CMSoundDescriptionFlavor`](cmsounddescriptionflavor.md) — Types that represent sound format descriptions.
- [`CMAudioFormatDescriptionCreateSummary(allocator:formatDescriptionArray:flags:formatDescriptionOut:)`](cmaudioformatdescriptioncreatesummary(allocator_formatdescriptionarray_flags_formatdescriptionout_)~1cf02f.md) — Creates a summary audio format description from an array of descriptions.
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
- [`CMVideoFormatDescriptionGetH264ParameterSetAtIndex(_:parameterSetIndex:parameterSetPointerOut:parameterSetSizeOut:parameterSetCountOut:nalUnitHeaderLengthOut:)`](cmvideoformatdescriptiongeth264parametersetatindex(__parametersetindex_parametersetpointerout_parametersetsizeout_parame~e0e0f7.md) — Returns a parameter set that an H.264 format description contains.
- [`CMVideoFormatDescriptionCopyAsBigEndianImageDescriptionBlockBuffer(allocator:videoFormatDescription:stringEncoding:flavor:blockBufferOut:)`](cmvideoformatdescriptioncopyasbigendianimagedescriptionblockbuffer(allocator_videoformatdescription_stringencoding_flavo~d4c29f.md) — Copies the contents of a video format description to a buffer in big-endian byte ordering.
- [`CMVideoFormatDescriptionCreateFromBigEndianImageDescriptionBlockBuffer(allocator:bigEndianImageDescriptionBlockBuffer:stringEncoding:flavor:formatDescriptionOut:)`](cmvideoformatdescriptioncreatefrombigendianimagedescriptionblockbuffer(allocator_bigendianimagedescriptionblockbuffer_st~84b6e0.md) — Creates a video format description from a big-endian image description inside a buffer.
- [`CMVideoFormatDescriptionCreateFromBigEndianImageDescriptionData(allocator:bigEndianImageDescriptionData:size:stringEncoding:flavor:formatDescriptionOut:)`](cmvideoformatdescriptioncreatefrombigendianimagedescriptiondata(allocator_bigendianimagedescriptiondata_size_stringencod~b9c0c0.md) — Creates a video format description from a big-endian image description structure.
- [`CMSwapBigEndianImageDescriptionToHost(_:_:)`](cmswapbigendianimagedescriptiontohost(____)~4b65c9.md) — Converts an image description data structure from big-endian to host-endian, in place.
- [`CMSwapHostEndianImageDescriptionToBig(_:_:)`](cmswaphostendianimagedescriptiontobig(____)~1aac58.md) — Converts an image description data structure from host-endian to big-endian, in place.

### Working with Muxed Descriptions

- [`CMMuxedFormatDescriptionCreate(allocator:muxType:extensions:formatDescriptionOut:)`](cmmuxedformatdescriptioncreate(allocator_muxtype_extensions_formatdescriptionout_)~549194.md) — Creates a format description for a muxed media stream.

### Working with Metadata Descriptions

- [`CMMetadataDescriptionFlavor`](cmmetadatadescriptionflavor.md) — Types that represent metadata format descriptions.
- [`CMMetadataFormatDescriptionCreateWithKeys(allocator:metadataType:keys:formatDescriptionOut:)`](cmmetadataformatdescriptioncreatewithkeys(allocator_metadatatype_keys_formatdescriptionout_)~a006d9.md) — Creates a metadata format description with the metadata keys you specify.
- [`CMMetadataFormatDescriptionGetKeyWithLocalID(_:localKeyID:)`](cmmetadataformatdescriptiongetkeywithlocalid(__localkeyid_)~9f96fa.md) — Returns the key for the local identifier.
- [`CMMetadataFormatDescriptionCopyAsBigEndianMetadataDescriptionBlockBuffer(allocator:metadataFormatDescription:flavor:blockBufferOut:)`](cmmetadataformatdescriptioncopyasbigendianmetadatadescriptionblockbuffer(allocator_metadataformatdescription_flavor_bloc~c67cf3.md) — Copies the contents of a metadata format description to a buffer in big-endian byte order.
- [`CMMetadataFormatDescriptionCreateByMergingMetadataFormatDescriptions(allocator:sourceDescription:otherSourceDescription:formatDescriptionOut:)`](cmmetadataformatdescriptioncreatebymergingmetadataformatdescriptions(allocator_sourcedescription_othersourcedescription_~b137a6.md) — Creates a metadata format description object by merging with another description.
- [`CMMetadataFormatDescriptionCreateFromBigEndianMetadataDescriptionBlockBuffer(allocator:bigEndianMetadataDescriptionBlockBuffer:flavor:formatDescriptionOut:)`](cmmetadataformatdescriptioncreatefrombigendianmetadatadescriptionblockbuffer(allocator_bigendianmetadatadescriptionblock~efc5b6.md) — Creates a metadata format description from a big-endian metadata description structure inside a buffer.
- [`CMMetadataFormatDescriptionCreateFromBigEndianMetadataDescriptionData(allocator:bigEndianMetadataDescriptionData:size:flavor:formatDescriptionOut:)`](cmmetadataformatdescriptioncreatefrombigendianmetadatadescriptiondata(allocator_bigendianmetadatadescriptiondata_size_fl~0ee291.md) — Creates a metadata format description from a big-endian metadata description structure.
- [`CMMetadataFormatDescriptionCreateWithMetadataFormatDescriptionAndMetadataSpecifications(allocator:sourceDescription:metadataSpecifications:formatDescriptionOut:)`](cmmetadataformatdescriptioncreatewithmetadataformatdescriptionandmetadataspecifications(allocator_sourcedescription_meta~25e13e.md) — Creates a metadata format description by extending an existing description with the values you specify.
- [`CMMetadataFormatDescriptionCreateWithMetadataSpecifications(allocator:metadataType:metadataSpecifications:formatDescriptionOut:)`](cmmetadataformatdescriptioncreatewithmetadataspecifications(allocator_metadatatype_metadataspecifications_formatdescript~13330e.md) — Creates a metadata format description with the specifications you specify.
- [`CMSwapBigEndianMetadataDescriptionToHost(_:_:)`](cmswapbigendianmetadatadescriptiontohost(____)~c64a3a.md) — Converts a metadata description data structure from big-endian to host-endian, in place.
- [`CMSwapHostEndianMetadataDescriptionToBig(_:_:)`](cmswaphostendianmetadatadescriptiontobig(____)~0ea87e.md) — Converts a metadata description data structure from host-endian to big-endian, in place.
- [`CMMetadataFormatDescriptionGetIdentifiers(_:)`](cmmetadataformatdescriptiongetidentifiers(__)~337be7.md) — Returns an array of metadata identifiers from a metadata format description.

### Working with Text Descriptions

- [`CMTextDescriptionFlavor`](cmtextdescriptionflavor.md) — Types that represent text format descriptions.
- [`CMTextFormatDescriptionGetDefaultStyle(_:localFontIDOut:boldOut:italicOut:underlineOut:fontSizeOut:colorComponentsOut:)`](cmtextformatdescriptiongetdefaultstyle(__localfontidout_boldout_italicout_underlineout_fontsizeout_colorcomponentsout_)~d47973.md) — Returns the default text style.
- [`CMTextFormatDescriptionGetDefaultTextBox(_:originIsAtTopLeft:heightOfTextTrack:defaultTextBoxOut:)`](cmtextformatdescriptiongetdefaulttextbox(__originisattopleft_heightoftexttrack_defaulttextboxout_)~73cc2e.md) — Returns the default text box.
- [`CMTextFormatDescriptionGetDisplayFlags(_:displayFlagsOut:)`](cmtextformatdescriptiongetdisplayflags(__displayflagsout_)~b9eef9.md) — Returns the display flags.
- [`CMTextFormatDescriptionGetFontName(_:localFontID:fontNameOut:)`](cmtextformatdescriptiongetfontname(__localfontid_fontnameout_)~b48175.md) — Returns a font name for a local font identifier.
- [`CMTextFormatDescriptionGetJustification(_:horizontalOut:verticalOut:)`](cmtextformatdescriptiongetjustification(__horizontalout_verticalout_)~1d15ed.md) — Returns the horizontal and vertical justification.
- [`CMTextFormatDescriptionCopyAsBigEndianTextDescriptionBlockBuffer(allocator:textFormatDescription:flavor:blockBufferOut:)`](cmtextformatdescriptioncopyasbigendiantextdescriptionblockbuffer(allocator_textformatdescription_flavor_blockbufferout_)~f655b2.md) — Copies the contents of a text format description to a buffer in big-endian byte order.
- [`CMTextFormatDescriptionCreateFromBigEndianTextDescriptionBlockBuffer(allocator:bigEndianTextDescriptionBlockBuffer:flavor:mediaType:formatDescriptionOut:)`](cmtextformatdescriptioncreatefrombigendiantextdescriptionblockbuffer(allocator_bigendiantextdescriptionblockbuffer_flavo~93b12c.md) — Creates a text format description from a big-endian text description structure inside a buffer.
- [`CMTextFormatDescriptionCreateFromBigEndianTextDescriptionData(allocator:bigEndianTextDescriptionData:size:flavor:mediaType:formatDescriptionOut:)`](cmtextformatdescriptioncreatefrombigendiantextdescriptiondata(allocator_bigendiantextdescriptiondata_size_flavor_mediaty~2be02a.md) — Creates a text format description from a big-endian text description structure.
- [`CMSwapBigEndianTextDescriptionToHost(_:_:)`](cmswapbigendiantextdescriptiontohost(____)~b37e70.md) — Converts a text description structure from big-endian to host-endian, in place.
- [`CMSwapHostEndianTextDescriptionToBig(_:_:)`](cmswaphostendiantextdescriptiontobig(____)~a9d00e.md) — Converts a text description structure from host-endian to big-endian, in place.

### Working with Time Code Descriptions

- [`CMTimeCodeDescriptionFlavor`](cmtimecodedescriptionflavor.md) — Types that represent time code format descriptions.
- [`CMTimeCodeFormatDescriptionCreate(allocator:timeCodeFormatType:frameDuration:frameQuanta:flags:extensions:formatDescriptionOut:)`](cmtimecodeformatdescriptioncreate(allocator_timecodeformattype_frameduration_framequanta_flags_extensions_formatdescript~176bf7.md) — Creates a format description for time code media.
- [`CMTimeCodeFormatDescriptionGetFrameDuration(_:)`](cmtimecodeformatdescriptiongetframeduration(__)~92bc6f.md) — Returns the duration of each frame.
- [`CMTimeCodeFormatDescriptionGetFrameQuanta(_:)`](cmtimecodeformatdescriptiongetframequanta(__)~c77385.md) — Returns the frames per second for a time code, or frames per tick in counter mode.
- [`CMTimeCodeFormatDescriptionGetTimeCodeFlags(_:)`](cmtimecodeformatdescriptiongettimecodeflags(__)~e2fb08.md) — Returns time code flags.
- [`CMTimeCodeFormatDescriptionCopyAsBigEndianTimeCodeDescriptionBlockBuffer(allocator:timeCodeFormatDescription:flavor:blockBufferOut:)`](cmtimecodeformatdescriptioncopyasbigendiantimecodedescriptionblockbuffer(allocator_timecodeformatdescription_flavor_bloc~6fc036.md) — Copies the contents of a time code format description to a buffer in big-endian byte order.
- [`CMTimeCodeFormatDescriptionCreateFromBigEndianTimeCodeDescriptionBlockBuffer(allocator:bigEndianTimeCodeDescriptionBlockBuffer:flavor:formatDescriptionOut:)`](cmtimecodeformatdescriptioncreatefrombigendiantimecodedescriptionblockbuffer(allocator_bigendiantimecodedescriptionblock~bdac96.md) — Creates a time code format description from a big-endian time code description data structure in a buffer.
- [`CMTimeCodeFormatDescriptionCreateFromBigEndianTimeCodeDescriptionData(allocator:bigEndianTimeCodeDescriptionData:size:flavor:formatDescriptionOut:)`](cmtimecodeformatdescriptioncreatefrombigendiantimecodedescriptiondata(allocator_bigendiantimecodedescriptiondata_size_fl~c223d8.md) — Creates a time code format description from a big-endian time code description structure.
- [`CMSwapBigEndianTimeCodeDescriptionToHost(_:_:)`](cmswapbigendiantimecodedescriptiontohost(____)~6aa1a3.md) — Converts a time code description data structure from big-endian to host-endian, in place.
- [`CMSwapHostEndianTimeCodeDescriptionToBig(_:_:)`](cmswaphostendiantimecodedescriptiontobig(____)~b7c1d8.md) — Converts a time code description data structure from host-endian to big-endian, in place.

### Working with Closed Captioning Descriptions

- [`CMClosedCaptionDescriptionFlavor`](cmclosedcaptiondescriptionflavor.md) — Types that represent closed caption format descriptions.
- [`CMClosedCaptionFormatDescriptionCopyAsBigEndianClosedCaptionDescriptionBlockBuffer(allocator:closedCaptionFormatDescription:flavor:blockBufferOut:)`](cmclosedcaptionformatdescriptioncopyasbigendianclosedcaptiondescriptionblockbuffer(allocator_closedcaptionformatdescript~119321.md) — Copies the contents of a closed caption format description to a buffer in big-endian byte order.
- [`CMClosedCaptionFormatDescriptionCreateFromBigEndianClosedCaptionDescriptionBlockBuffer(allocator:bigEndianClosedCaptionDescriptionBlockBuffer:flavor:formatDescriptionOut:)`](cmclosedcaptionformatdescriptioncreatefrombigendianclosedcaptiondescriptionblockbuffer(allocator_bigendianclosedcaptiond~51e2ed.md) — Creates a closed caption format description from a big-endian closed caption description structure in a buffer.
- [`CMClosedCaptionFormatDescriptionCreateFromBigEndianClosedCaptionDescriptionData(allocator:bigEndianClosedCaptionDescriptionData:size:flavor:formatDescriptionOut:)`](cmclosedcaptionformatdescriptioncreatefrombigendianclosedcaptiondescriptiondata(allocator_bigendianclosedcaptiondescript~c4e9aa.md) — Creates a closed caption format description from a big-endian closed caption description structure.
- [`CMSwapHostEndianClosedCaptionDescriptionToBig(_:_:)`](cmswaphostendianclosedcaptiondescriptiontobig(____)~e63d43.md) — Converts a closed caption description structure from host-endian to big-endian, in place.
- [`CMSwapBigEndianClosedCaptionDescriptionToHost(_:_:)`](cmswapbigendianclosedcaptiondescriptiontohost(____)~4bafa7.md) — Converts a closed caption description structure from big-endian to host-endian, in place.

### Format Description Types

- [`CMFormatDescription`](cmformatdescription.md) — An object that describes a media format descriptor.
- [`CMAudioFormatDescription`](cmaudioformatdescription.md) — A type you use to interact with audio format descriptions.
- [`CMClosedCaptionFormatDescription`](cmclosedcaptionformatdescription.md) — A type you use to interact with closed caption format descriptions.
- [`CMMetadataFormatDescription`](cmmetadataformatdescription.md) — A type you use to interact with metadata format descriptions.
- [`CMMuxedFormatDescription`](cmmuxedformatdescription.md) — A type you use to interact with muxed format descriptions.
- [`CMTextFormatDescription`](cmtextformatdescription.md) — A type you use to interact with text format descriptions.
- [`CMTimeCodeFormatDescription`](cmtimecodeformatdescription.md) — A type you use to interact with time code format descriptions.
- [`CMVideoFormatDescription`](cmvideoformatdescription.md) — A type you use to interact with video format descriptions.

### Format Description Extension Keys

- [`kCMFormatDescriptionExtension_ContentColorVolume`](kcmformatdescriptionextension_contentcolorvolume.md)
- [`kCMFormatDescriptionExtension_HasAdditionalViews`](kcmformatdescriptionextension_hasadditionalviews.md)
- [`kCMFormatDescriptionExtension_HasLeftStereoEyeView`](kcmformatdescriptionextension_hasleftstereoeyeview.md)
- [`kCMFormatDescriptionExtension_HasRightStereoEyeView`](kcmformatdescriptionextension_hasrightstereoeyeview.md)
- [`kCMFormatDescriptionExtension_HeroEye`](kcmformatdescriptionextension_heroeye.md)
- [`kCMFormatDescriptionExtension_HorizontalDisparityAdjustment`](kcmformatdescriptionextension_horizontaldisparityadjustment.md)
- [`kCMFormatDescriptionExtension_LogTransferFunction`](kcmformatdescriptionextension_logtransferfunction.md)
- [`kCMFormatDescriptionExtension_StereoCameraBaseline`](kcmformatdescriptionextension_stereocamerabaseline.md)
- [`kCMFormatDescriptionHeroEye_Left`](kcmformatdescriptionheroeye_left.md)
- [`kCMFormatDescriptionHeroEye_Right`](kcmformatdescriptionheroeye_right.md)

### Format Types

- [`CMClosedCaptionFormatType`](cmclosedcaptionformattype.md) — A closed caption format type.
- [`CMMetadataFormatType`](cmmetadataformattype.md) — A metadata format type.
- [Metadata Format Types](metadata-format-types.md) — Constants that represent media format types.
- [`CMSubtitleFormatType`](cmsubtitleformattype.md) — A type that represents a text subtitle format.
- [Subtitle Format Types](subtitle-format-types.md) — Constants that represent subtitle format types.
- [`CMTimeCodeFormatType`](cmtimecodeformattype.md) — A time code format type.
- [Time Code Formats](time-code-formats.md) — Constants that represent time code format types.
- [`CMTextFormatType`](cmtextformattype.md) — A text format type.
- [`CMPixelFormatType`](cmpixelformattype.md) — A pixel format type.
- [Tagged Buffer Group Format Types](tagged-buffergroup-format-types.md)

### Data Types

- [`CMVideoDimensions`](cmvideodimensions.md) — A structure that represents video dimensions.
- [`CMAudioFormatDescriptionMask`](cmaudioformatdescriptionmask.md) — A type for mask bits that represent parts of an audio format description.
- [`CMMediaType`](cmmediatype.md) — Constants that represent media types.
- [`CMAudioCodecType`](cmaudiocodectype.md) — An audio codec type.
- [`CMVideoCodecType`](cmvideocodectype.md) — A video codec type.
- [`CMTextDisplayFlags`](cmtextdisplayflags.md) — An integer value that describes the display mode flags for text media.
- [`CMTextJustificationValue`](cmtextjustificationvalue.md) — An integer value that describes the justification modes for text media.
- [Media Type Constants](media-type-constants.md) — Constants that represent media types.
- [Muxed Stream Types](muxed-stream-types.md) — Constants that represent muxed stream types.
- [Audio Codec Types](audio-codec-types.md) — Constants that represent audio codec types.

### Constants

- [Audio Format Description Mask Codes](audio-format-desc-codes.md) — Mask codes that identify audio formats.
- [Chroma Location Extension Constants](chroma-location-extension-constants.md) — Constants that identify chroma location extensions.
- [Clean Aperture Extension Constants](clean-aperture-extension-constants.md) — Constants that identify clean aperture extensions.
- [Closed Caption Format Type Constants](closed-caption-formats.md) — Types that identify closed caption formats.
- [Color Primary Extension Constants](color-primary-extension-constants.md) — Constants that identify color primary extensions.
- [Field Detail Extension Constants](field-detail-extension-constants.md) — Constants that identify field detail extensions.
- [Format Description Bridge Error Codes](format-description-bridge-errors.md) — Bridge errors the system returns from format description calls.
- [Format Description Constants](format-description-constants.md) — Constants that identify format descriptions.
- [Format Description Error Codes](format-description-errors.md) — Errors the system returns from format description calls.
- [HEVC Temporal Level Info Constants](hevc-temporal-level-info-constants.md) — Constants that identify HEVC temporal level information.
- [Metadata Format Description Constants](metadata-format-description-constants.md) — Constants that identify metadata format descriptions.
- [MPEG-2-conformant Formats](mpeg-2-conformant-formats.md) — Constants that identify MPEG-2 formats.
- [Pixel Aspect Ratio Extension Constants](pixel-aspect-ratio-extension-constants.md) — Constants that identify pixel aspect ratio extensions.
- [Text Display Flags](text-display-flags.md) — Flags that identify text display methods.
- [Text Format Constants](text-format-constants.md) — Types that identify text formats.
- [Text Format Description Constants](text-format-description-constants.md) — Constants that identify text format descriptions.
- [Text Justification Constants](text-justification-constants.md) — Types that identify text justifications.
- [Time Code Flags](time-code-flags.md) — Flags that identify time codes.
- [Time Code Format Description Constants](time-code-format-description-constants.md) — Constants that identify time code format descriptions.
- [Transfer Function Extension Constants](transfer-function-extension-constants.md) — Constants that identify transfer function extensions.
- [Video Codec Constants](video-codec-constants.md) — Types that identify video codecs.
- [Video Pixel Formats](video-pixel-formats.md) — Constants that identify video pixel formats.
- [Video Profile Constants](video-profile-constants.md) — Constants that identify video profiles.
- [YCbCrMatrix Extension Constants](ycbcrmatrix-extension-constants.md) — Constants that identify YCbCrMatrix extensions.

## See Also

### Sample Processing

- [CMSampleBuffer](cmsamplebuffer-api.md) — An object that contains zero or more media samples of a uniform media type.
- [CMBlockBuffer](cmblockbuffer-api.md) — An object the system uses to move blocks of memory through a processing system.
- [CMTaggedBufferGroup](cmtaggedbuffergroup.md) — Objective-C types and interfaces for working with Core Media tagged buffer groups.
- [CMAttachment](cmattachment-api.md) — Add supporting metadata to sample buffers.
- [`CMTaggedBuffer`](cmtaggedbuffer.md) — An instance of a media buffer containing metadata tags.
- [`CMMutableDataBlockBuffer`](cmmutabledatablockbuffer.md) — A block buffer that provides read-write access to a range of bytes.
- [`CMReadOnlyDataBlockBuffer`](cmreadonlydatablockbuffer.md) — A block buffer that provides read-only access to the a range of bytes.
- [`CMReadySampleBuffer`](cmreadysamplebuffer.md) — Buffer carrying readily available samples of media data.
- [`CMSampleDataReference`](cmsampledatareference.md) — References sample data in at a URL.
- [`CMTaggedDynamicBuffer`](cmtaggeddynamicbuffer.md) — Contains a collection of tags associated with a read-only media buffer.
