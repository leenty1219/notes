---
title: "AttributeScopes.SpeechAttributes"
path: /documentation/foundation/attributescopes/speechattributes
url: https://developer.apple.com/documentation/foundation/attributescopes/speechattributes
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AttributeScopes.SpeechAttributes

*Structure*

**Availability:** iOS 26.0+, iPadOS 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
struct SpeechAttributes
```

## Topics

### Structures

- [`AttributeScopes.SpeechAttributes.ConfidenceAttribute`](speechattributes/confidenceattribute.md) — A confidence level (0–1) of the associated transcription text.
- [`AttributeScopes.SpeechAttributes.TimeRangeAttribute`](speechattributes/timerangeattribute.md) — The time range in the source audio corresponding to the associated transcription text.

### Instance Properties

- [`audioTimeRange`](speechattributes/audiotimerange.md)
- [`transcriptionConfidence`](speechattributes/transcriptionconfidence.md)

## Relationships

### Conforms To

- [`AttributeScope`](../attributescope.md) — A type that organizes attributes into a grouping, and supports dynamic member lookup and serialization of attribute keys.
- [`DecodingConfigurationProviding`](../decodingconfigurationproviding.md) — A protocol whose conformers provide a configuration instance to help decode types that don’t support encoding by themselves.
- [`EncodingConfigurationProviding`](../encodingconfigurationproviding.md) — A protocol whose conformers provide a configuration instance to help encode types that don’t support encoding by themselves.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
