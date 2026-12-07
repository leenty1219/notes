---
title: "kCMSampleAttachmentKey_IsDependedOnByOthers"
path: /documentation/coremedia/kcmsampleattachmentkey_isdependedonbyothers
url: https://developer.apple.com/documentation/coremedia/kcmsampleattachmentkey_isdependedonbyothers
kind: var
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# kCMSampleAttachmentKey_IsDependedOnByOthers

*Global Variable*

Indicates whether other samples depend on this sample for decoding (type `CFBoolean`).

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
let kCMSampleAttachmentKey_IsDependedOnByOthers: CFString
```

## Discussion

This key has no default value. If this key is not present, dependency information for the sample is unknown. If this key is present and its value is [`kCFBooleanFalse`](../corefoundation/kcfbooleanfalse.md), the frame is considered droppable.

This attachment is read from and written to media files.

## See Also

### Sample Keys

- [`kCMSampleAttachmentKey_NotSync`](kcmsampleattachmentkey_notsync.md) — Indicates whether the sample is a sync sample (type `CFBoolean`, default false).
- [`kCMSampleAttachmentKey_PartialSync`](kcmsampleattachmentkey_partialsync.md) — Indicates whether the sample is a partial sync sample (type `CFBoolean`, default false).
- [`kCMSampleAttachmentKey_DependsOnOthers`](kcmsampleattachmentkey_dependsonothers.md) — Indicates whether the sample depends on other samples for decoding (type `CFBoolean`).
- [`kCMSampleAttachmentKey_DisplayImmediately`](kcmsampleattachmentkey_displayimmediately.md) — Indicates whether the sample should be displayed immediately (type `CFBoolean`, default false).
- [`kCMSampleAttachmentKey_DoNotDisplay`](kcmsampleattachmentkey_donotdisplay.md) — Indicates whether the sample should be decoded but not displayed (type `CFBoolean`, default false).
- [`kCMSampleAttachmentKey_EarlierDisplayTimesAllowed`](kcmsampleattachmentkey_earlierdisplaytimesallowed.md) — Indicates whether later samples may have earlier display times (type `CFBoolean`).
- [`kCMSampleAttachmentKey_HasRedundantCoding`](kcmsampleattachmentkey_hasredundantcoding.md) — Indicates whether the sample has redundant coding (type `CFBoolean`).
- [`kCMSampleAttachmentKey_PostDecodeProcessingMetadata`](kcmsampleattachmentkey_postdecodeprocessingmetadata.md)
