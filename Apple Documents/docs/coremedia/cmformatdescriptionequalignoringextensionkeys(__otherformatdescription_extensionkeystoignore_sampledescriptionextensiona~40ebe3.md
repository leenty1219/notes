---
title: "CMFormatDescriptionEqualIgnoringExtensionKeys(_:otherFormatDescription:extensionKeysToIgnore:sampleDescriptionExtensionAtomKeysToIgnore:)"
path: /documentation/coremedia/cmformatdescriptionequalignoringextensionkeys(_:otherformatdescription:extensionkeystoignore:sampledescriptionextensionatomkeystoignore:)
url: https://developer.apple.com/documentation/coremedia/cmformatdescriptionequalignoringextensionkeys(_:otherformatdescription:extensionkeystoignore:sampledescriptionextensionatomkeystoignore:)
kind: func
module: Core Media
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMFormatDescriptionEqualIgnoringExtensionKeys(_:otherFormatDescription:extensionKeysToIgnore:sampleDescriptionExtensionAtomKeysToIgnore:)

*Function*

Returns a Boolean value that indicates whether two format descriptions are equal, ignoring differences in the extension keys you specify.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMFormatDescriptionEqualIgnoringExtensionKeys(_ formatDescription: CMFormatDescription?, otherFormatDescription: CMFormatDescription?, extensionKeysToIgnore formatDescriptionExtensionKeysToIgnore: CFTypeRef?, sampleDescriptionExtensionAtomKeysToIgnore: CFTypeRef?) -> Bool
```

## Parameters

- `formatDescription`: The first description to compare.
- `otherFormatDescription`: The second description to compare.
- `formatDescriptionExtensionKeysToIgnore`: A single format description extension key (`CFString`) or an array (`CFArray`) of keys.
- `sampleDescriptionExtensionAtomKeysToIgnore`: A single sample description extension atom key (four-character `CFString`) or an array (`CFArray`) of such keys.

## Return Value

[`true`](../swift/true.md) if the two descriptions are equal; otherwise, [`false`](../swift/false.md).

## Discussion

When you specify any keys, the function ignores `kCMFormatDescriptionExtension_VerbatimSampleDescription` and `kCMFormatDescriptionExtension_VerbatimISOSampleEntry` for the purpose of comparison.

> **Note**
>
>  This function is `NULL` safe.

For extension atom keys, see [`kCMFormatDescriptionExtension_SampleDescriptionExtensionAtoms`](kcmformatdescriptionextension_sampledescriptionextensionatoms.md).

## See Also

### Comparing Format Descriptions

- [`CMFormatDescriptionEqual(_:otherFormatDescription:)`](cmformatdescriptionequal(__otherformatdescription_)~6e7a0e.md) — Returns a Boolean value that indicates whether two format descriptions are equal.
