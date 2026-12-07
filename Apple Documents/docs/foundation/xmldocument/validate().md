---
title: "validate()"
path: /documentation/foundation/xmldocument/validate()
url: https://developer.apple.com/documentation/foundation/xmldocument/validate()
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# validate()

*Instance Method*

Validates the document against the governing schema and returns whether the document conforms to the schema.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func validate() throws
```

## Discussion

The constants indicating the kind of validation errors are emitted by the underlying parser; see `NSXMLParser.h` for most of these constants. If the schema is defined with a DTD, this method uses the [`XMLDTD`](../xmldtd.md) object set for the receiver for validation. If the schema is based on XML Schema, the method uses the URL specified as the value of the `xsi:schemaLocation` attribute of the root element.

You can validate an XML document when it is first processed by specifying the `NSXMLDocumentValidate` option when you initialize an `NSXMLDocument` object with the [`init(contentsOf:options:)`](init(contentsof_options_)~d45eaa.md), [`init(data:options:)`](init(data_options_)~d4c873.md), or [`init(xmlString:options:)`](init(xmlstring_options_)-65m2r~506a96.md) methods.

> **Handling Errors in Swift**
>
>  In Swift, this method returns `Void` and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.
