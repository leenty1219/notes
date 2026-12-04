---
title: "read(fromFileURL:options:documentAttributes:)"
path: /documentation/foundation/nsmutableattributedstring/read(fromfileurl:options:documentattributes:)
url: https://developer.apple.com/documentation/foundation/nsmutableattributedstring/read(fromfileurl:options:documentattributes:)
kind: method
module: Foundation
platforms: "iOS 7.0+ (deprecated 9.0), iPadOS 7.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), watchOS 2.0+ (deprecated 2.0)"
---

# read(fromFileURL:options:documentAttributes:)

*Instance Method*

Sets the contents of the receiver from the file at the given URL.

**Availability:** iOS 7.0+ (deprecated 9.0), iPadOS 7.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), watchOS 2.0+ (deprecated 2.0)

```swift
func read(fromFileURL url: URL, options opts: [AnyHashable : Any] = [:], documentAttributes dict: AutoreleasingUnsafeMutablePointer<NSDictionary?>?) throws
```

## Parameters

- `url`: The location of the file providing text data.
- `opts`: The option keys for importing the document. For a list of possible values, see “Option keys for importing documents” in [`NSAttributedString`](../nsattributedstring.md).
- `dict`: On return, contains the document attributes. For a list of possible values, see “Document Attributes” in [`NSAttributedString`](../nsattributedstring.md).

## Discussion

For RTF formatted files, the contents of the file are appended to the previous string instead of replacing the previous string.

> **Handling Errors in Swift**
>
>  In Swift, this method returns `Void` and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Deprecated

- [`read(from:options:documentAttributes:)`](read(from_options_documentattributes_)-967j7~a1e216.md) — Sets the contents of the receiver from the specified data object`.` *(deprecated)*
- [`read(from:options:documentAttributes:)`](read(from_options_documentattributes_)-85y1d~78da21.md) — Sets the contents of receiver from the file at the specified URL. *(deprecated)*
