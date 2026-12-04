---
title: "init(xmlString:)"
path: /documentation/foundation/xmlelement/init(xmlstring:)-7vkg7
url: https://developer.apple.com/documentation/foundation/xmlelement/init(xmlstring:)-7vkg7
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(xmlString:)

*Initializer*

Returns an `NSXMLElement` object created from a specified string containing XML markup.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init(xmlString string: String) throws
```

## Parameters

- `string`: A string containing XML markup for an element.

## Return Value

The initialized `NSXMLElement` object or `nil` if initialization did not succeed.

## Discussion

> **Handling Errors in Swift**
>
>  In Swift, this API is imported as an initializer and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Initializing NSXMLElement Objects

- [`init(name:)`](init(name_)~532708.md) — Returns an `NSXMLElement` object initialized with the specified name.
- [`init(name:stringValue:)`](init(name_stringvalue_)~83b98d.md) — Returns an `NSXMLElement` object initialized with a specified name and a single text-node child containing a specified value.
- [`init(name:uri:)`](init(name_uri_)-1r286~bb5a53.md) — Returns an `NSXMLElement` object initialized with the specified name and URI.
- [`init(kind:options:)`](init(kind_options_)~12436b.md)
