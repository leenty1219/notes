---
title: "CMFormatDescriptionEqual(_:otherFormatDescription:)"
path: /documentation/coremedia/cmformatdescriptionequal(_:otherformatdescription:)
url: https://developer.apple.com/documentation/coremedia/cmformatdescriptionequal(_:otherformatdescription:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMFormatDescriptionEqual(_:otherFormatDescription:)

*Function*

Returns a Boolean value that indicates whether two format descriptions are equal.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMFormatDescriptionEqual(_ formatDescription: CMFormatDescription?, otherFormatDescription: CMFormatDescription?) -> Bool
```

## Parameters

- `formatDescription`: The first description to compare.
- `otherFormatDescription`: The second description to compare.

## Return Value

[`true`](../swift/true.md) if the two descriptions are equal; otherwise, [`false`](../swift/false.md).

## Discussion

This calls `CFEqual` on the provided `CMFormatDescription` objects. In contrast to the Core Foundation call it is `NULL` safe.

## See Also

### Comparing Format Descriptions

- [`CMFormatDescriptionEqualIgnoringExtensionKeys(_:otherFormatDescription:extensionKeysToIgnore:sampleDescriptionExtensionAtomKeysToIgnore:)`](cmformatdescriptionequalignoringextensionkeys(__otherformatdescription_extensionkeystoignore_sampledescriptionextensiona~40ebe3.md) — Returns a Boolean value that indicates whether two format descriptions are equal, ignoring differences in the extension keys you specify.
