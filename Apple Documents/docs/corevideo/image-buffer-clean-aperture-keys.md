---
title: "Image Buffer Clean Aperture Keys"
path: /documentation/corevideo/image-buffer-clean-aperture-keys
url: https://developer.apple.com/documentation/corevideo/image-buffer-clean-aperture-keys
kind: collectionGroup
module: Core Video
---

# Image Buffer Clean Aperture Keys

*API Collection*

Keys that describe the clean aperture of an image buffer.

## Overview

Define these key-value pairs in a [`CFDictionary`](../corefoundation/cfdictionary.md) instance and use the [`kCVImageBufferCleanApertureKey`](kcvimagebuffercleanaperturekey.md) or [`kCVImageBufferPreferredCleanApertureKey`](kcvimagebufferpreferredcleanaperturekey.md) key to attach it to the image buffer. An image’s clean aperture is a region of video that’s free from transition artifacts caused by the encoding of the signal. This is the region of video to display.

## Topics

### Constants

- [`kCVImageBufferCleanApertureWidthKey`](kcvimagebuffercleanaperturewidthkey.md) — A key to the clean aperture width of the image buffer.
- [`kCVImageBufferCleanApertureHeightKey`](kcvimagebuffercleanapertureheightkey.md) — A key to the clean aperture height of the image buffer.
- [`kCVImageBufferCleanApertureHorizontalOffsetKey`](kcvimagebuffercleanaperturehorizontaloffsetkey.md) — A key to the clean aperture horizontal offset value from the center of the image buffer.
- [`kCVImageBufferCleanApertureVerticalOffsetKey`](kcvimagebuffercleanapertureverticaloffsetkey.md) — A key to the clean aperture vertical offset value from the center of the image buffer.

## See Also

### Constants

- [Image Buffer Attachment Keys](image-buffer-attachment-keys.md) — Keys that describe the attachment types associated with image buffers.
- [Image Buffer Pixel Aspect Ratio Keys](image-buffer-pixel-aspect-ratio-keys.md) — Keys that describe the pixel aspect ratio of an image buffer.
- [Image Buffer Display Dimensions Keys](image-buffer-display-dimensions-keys.md) — Keys that describe the display dimensions of an image buffer.
- [Image Buffer Field Detail Constants](image-buffer-field-detail-constants.md) — Constants that indicate the field order of interlaced video in an image buffer.
- [Image Buffer YCbCr Matrix Constants](image-buffer-ycbcr-matrix-constants.md) — Constants that indicate the type of conversion matrix Core Video uses when it converts image buffer data from the YCbCr color space to the RGB color space.
- [Image Buffer Color Primaries Constants](image-buffer-color-primaries-constants.md) — Constants that indicate the color primaries gamut for the image buffer.
- [Image Buffer Transfer Function Constants](image-buffer-transfer-function-constants.md) — Constants that indicate the transfer function for the image buffer.
- [Image Buffer Chroma Location Constants](image-buffer-chroma-location-constants.md) — Constants that indicate locations for chroma samples in the image buffer.
- [Image Buffer Chroma Subsampling Constants](image-buffer-chroma-subsampling-constants.md) — Constants that indicate the original format of subsampled data in the image buffer before conversion to 422/2vuy format.
- [Image Buffer Display Mask Rectangle Keys](image-buffer-display-mask-rectangle-keys.md) — Keys that describe the display dimensions of an image buffer mask.
- [`kCVImageBufferDisplayMaskRectangleKey`](kcvimagebufferdisplaymaskrectanglekey.md) — Specifies the rectangular display area within the image.
- [`kCVImageBufferDisplayMaskRectangleStereoLeftKey`](kcvimagebufferdisplaymaskrectanglestereoleftkey.md) — Specifies the rectangular display area within the left-eye view of stereo images, using the same keys as `kCVImageBufferDisplayMaskRectangleKey`.
- [`kCVImageBufferDisplayMaskRectangleStereoRightKey`](kcvimagebufferdisplaymaskrectanglestereorightkey.md) — Specifies the rectangular display area within the right-eye view of stereo images, using the same keys as `kCVImageBufferDisplayMaskRectangleKey`.
