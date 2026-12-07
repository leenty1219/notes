---
title: "CFURLEnumeratorOptions"
path: /documentation/corefoundation/cfurlenumeratoroptions
url: https://developer.apple.com/documentation/corefoundation/cfurlenumeratoroptions
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLEnumeratorOptions

*Structure*

Options for controlling enumerator behavior.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFURLEnumeratorOptions
```

## Topics

### Constants

- [`descendRecursively`](cfurlenumeratoroptions/descendrecursively.md) — The enumerator recurses into each subdirectory enumerated.
- [`skipInvisibles`](cfurlenumeratoroptions/skipinvisibles.md) — The enumerator skips “hidden” or “invisible” objects.
- [`generateFileReferenceURLs`](cfurlenumeratoroptions/generatefilereferenceurls.md) — The enumerator generates file reference URLs instead of file path URLs.
- [`skipPackageContents`](cfurlenumeratoroptions/skippackagecontents.md) — The enumerator skips package directory contents.
- [`includeDirectoriesPreOrder`](cfurlenumeratoroptions/includedirectoriespreorder.md) — If provided along with the [`descendRecursively`](cfurlenumeratoroptions/descendrecursively.md) option, the recursive enumerator returns a directory’s URL before returning the URLs of the directory’s descendents.
- [`includeDirectoriesPostOrder`](cfurlenumeratoroptions/includedirectoriespostorder.md) — If provided along with the [`descendRecursively`](cfurlenumeratoroptions/descendrecursively.md) option, the recursive enumerator returns a directory’s URL after returning the URLs of the directory’s descendents.

### Initializers

- [`init(rawValue:)`](cfurlenumeratoroptions/init(rawvalue_)~856649.md)

### Type Properties

- [`generateRelativePathURLs`](cfurlenumeratoroptions/generaterelativepathurls.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Enumerations

- [`CFFileSecurityClearOptions`](cffilesecurityclearoptions.md)
- [`CFISO8601DateFormatOptions`](cfiso8601dateformatoptions.md)
- [`CFRunLoopRunResult`](cfrunlooprunresult.md)
- [`CFURLEnumeratorResult`](cfurlenumeratorresult.md) — Result codes from the [`CFURLEnumeratorGetNextURL(_:_:_:)`](cfurlenumeratorgetnexturl(______)~998766.md) function.
- [`CGRectEdge`](cgrectedge.md)
