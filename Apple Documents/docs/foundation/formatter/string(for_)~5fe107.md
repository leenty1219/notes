---
title: "string(for:)"
path: /documentation/foundation/formatter/string(for:)
url: https://developer.apple.com/documentation/foundation/formatter/string(for:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# string(for:)

*Instance Method*

The default implementation of this method raises an exception.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func string(for obj: Any?) -> String?
```

## Parameters

- `obj`: The object for which a textual representation is returned.

## Return Value

An `NSString` object that textually represents `object` for display. Returns `nil` if `object` is not of the correct class.

## Discussion

When implementing a subclass, return the `NSString` object that textually represents the cell’s object for display and—if [`editingString(for:)`](editingstring(for_)~6436a3.md) is unimplemented—for editing. First test the passed-in object to see if it’s of the correct class. If it isn’t, return `nil`; but if it is of the right class, return a properly formatted and, if necessary, localized string. (See the specification of the [`NSString`](../nsstring.md) class for formatting and localizing details.)

The following implementation (which is paired with the [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) example above) prefixes a two-digit float representation with a dollar sign:

```objc
- (NSString *)stringForObjectValue:(id)anObject {
 
    if (![anObject isKindOfClass:[NSNumber class]]) {
        return nil;
    }
    return [NSString stringWithFormat:@"$%.2f", [anObject  floatValue]];
}
```

## See Also

### Related Documentation

- [Data Formatting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DataFormatting/DataFormatting.html#//apple_ref/doc/uid/10000029i)
- [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) — The default implementation of this method raises an exception.

### Getting Textual Representations of Object Values

- [`attributedString(for:withDefaultAttributes:)`](attributedstring(for_withdefaultattributes_)~008b64.md) — The default implementation returns `nil` to indicate that the formatter object does not provide an attributed string.
- [`editingString(for:)`](editingstring(for_)~6436a3.md) — The default implementation of this method invokes [`string(for:)`](string(for_)~5fe107.md).
