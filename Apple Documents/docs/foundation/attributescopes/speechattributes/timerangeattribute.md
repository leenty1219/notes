---
title: "AttributeScopes.SpeechAttributes.TimeRangeAttribute"
path: /documentation/foundation/attributescopes/speechattributes/timerangeattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/speechattributes/timerangeattribute
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AttributeScopes.SpeechAttributes.TimeRangeAttribute

*Structure*

The time range in the source audio corresponding to the associated transcription text.

**Availability:** iOS 26.0+, iPadOS 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
struct TimeRangeAttribute
```

## Overview

> **Tip**
>
> Use [`rangeOfAudioTimeRangeAttributes(intersecting:)`](../../attributedstring/rangeofaudiotimerangeattributes(intersecting_)~4851f2.md) to locate text corresponding to a source audio time range.

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`DecodableAttributedStringKey`](../../decodableattributedstringkey.md) — A protocol that defines how an attribute key decodes its value.
- [`EncodableAttributedStringKey`](../../encodableattributedstringkey.md) — A protocol that defines how an attribute key encodes its value.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
