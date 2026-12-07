---
title: "CMSwapHostEndianClosedCaptionDescriptionToBig(_:_:)"
path: /documentation/coremedia/cmswaphostendianclosedcaptiondescriptiontobig(_:_:)
url: https://developer.apple.com/documentation/coremedia/cmswaphostendianclosedcaptiondescriptiontobig(_:_:)
kind: func
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSwapHostEndianClosedCaptionDescriptionToBig(_:_:)

*Function*

Converts a closed caption description structure from host-endian to big-endian, in place.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSwapHostEndianClosedCaptionDescriptionToBig(_ closedCaptionDescriptionData: UnsafeMutablePointer<UInt8>, _ closedCaptionDescriptionSize: Int) -> OSStatus
```

## Parameters

- `closedCaptionDescriptionData`: ClosedCaptionDescription data structure in host-endian byte ordering to be converted to big-endian byte ordering.
- `closedCaptionDescriptionSize`: Size of ClosedCaptionDescription data structure.

## See Also

### Working with Closed Captioning Descriptions

- [`CMClosedCaptionDescriptionFlavor`](cmclosedcaptiondescriptionflavor.md) — Types that represent closed caption format descriptions.
- [`CMClosedCaptionFormatDescriptionCopyAsBigEndianClosedCaptionDescriptionBlockBuffer(allocator:closedCaptionFormatDescription:flavor:blockBufferOut:)`](cmclosedcaptionformatdescriptioncopyasbigendianclosedcaptiondescriptionblockbuffer(allocator_closedcaptionformatdescript~119321.md) — Copies the contents of a closed caption format description to a buffer in big-endian byte order.
- [`CMClosedCaptionFormatDescriptionCreateFromBigEndianClosedCaptionDescriptionBlockBuffer(allocator:bigEndianClosedCaptionDescriptionBlockBuffer:flavor:formatDescriptionOut:)`](cmclosedcaptionformatdescriptioncreatefrombigendianclosedcaptiondescriptionblockbuffer(allocator_bigendianclosedcaptiond~51e2ed.md) — Creates a closed caption format description from a big-endian closed caption description structure in a buffer.
- [`CMClosedCaptionFormatDescriptionCreateFromBigEndianClosedCaptionDescriptionData(allocator:bigEndianClosedCaptionDescriptionData:size:flavor:formatDescriptionOut:)`](cmclosedcaptionformatdescriptioncreatefrombigendianclosedcaptiondescriptiondata(allocator_bigendianclosedcaptiondescript~c4e9aa.md) — Creates a closed caption format description from a big-endian closed caption description structure.
- [`CMSwapBigEndianClosedCaptionDescriptionToHost(_:_:)`](cmswapbigendianclosedcaptiondescriptiontohost(____)~4bafa7.md) — Converts a closed caption description structure from big-endian to host-endian, in place.
