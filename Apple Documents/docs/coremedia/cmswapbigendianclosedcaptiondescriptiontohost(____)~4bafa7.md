---
title: "CMSwapBigEndianClosedCaptionDescriptionToHost(_:_:)"
path: /documentation/coremedia/cmswapbigendianclosedcaptiondescriptiontohost(_:_:)
url: https://developer.apple.com/documentation/coremedia/cmswapbigendianclosedcaptiondescriptiontohost(_:_:)
kind: func
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSwapBigEndianClosedCaptionDescriptionToHost(_:_:)

*Function*

Converts a closed caption description structure from big-endian to host-endian, in place.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSwapBigEndianClosedCaptionDescriptionToHost(_ closedCaptionDescriptionData: UnsafeMutablePointer<UInt8>, _ closedCaptionDescriptionSize: Int) -> OSStatus
```

## Parameters

- `closedCaptionDescriptionData`: ClosedCaptionDescription data structure in big-endian byte ordering to be converted to host-endian byte ordering.
- `closedCaptionDescriptionSize`: Size of ClosedCaptionDescription data structure.

## See Also

### Working with Closed Captioning Descriptions

- [`CMClosedCaptionDescriptionFlavor`](cmclosedcaptiondescriptionflavor.md) — Types that represent closed caption format descriptions.
- [`CMClosedCaptionFormatDescriptionCopyAsBigEndianClosedCaptionDescriptionBlockBuffer(allocator:closedCaptionFormatDescription:flavor:blockBufferOut:)`](cmclosedcaptionformatdescriptioncopyasbigendianclosedcaptiondescriptionblockbuffer(allocator_closedcaptionformatdescript~119321.md) — Copies the contents of a closed caption format description to a buffer in big-endian byte order.
- [`CMClosedCaptionFormatDescriptionCreateFromBigEndianClosedCaptionDescriptionBlockBuffer(allocator:bigEndianClosedCaptionDescriptionBlockBuffer:flavor:formatDescriptionOut:)`](cmclosedcaptionformatdescriptioncreatefrombigendianclosedcaptiondescriptionblockbuffer(allocator_bigendianclosedcaptiond~51e2ed.md) — Creates a closed caption format description from a big-endian closed caption description structure in a buffer.
- [`CMClosedCaptionFormatDescriptionCreateFromBigEndianClosedCaptionDescriptionData(allocator:bigEndianClosedCaptionDescriptionData:size:flavor:formatDescriptionOut:)`](cmclosedcaptionformatdescriptioncreatefrombigendianclosedcaptiondescriptiondata(allocator_bigendianclosedcaptiondescript~c4e9aa.md) — Creates a closed caption format description from a big-endian closed caption description structure.
- [`CMSwapHostEndianClosedCaptionDescriptionToBig(_:_:)`](cmswaphostendianclosedcaptiondescriptiontobig(____)~e63d43.md) — Converts a closed caption description structure from host-endian to big-endian, in place.
