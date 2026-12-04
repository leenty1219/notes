---
title: "getObjectValue(_:for:errorDescription:)"
path: /documentation/foundation/massformatter/getobjectvalue(_:for:errordescription:)
url: https://developer.apple.com/documentation/foundation/massformatter/getobjectvalue(_:for:errordescription:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getObjectValue(_:for:errorDescription:)

*Instance Method*

This method is not supported for the `NSMassFormatter` class.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getObjectValue(_ obj: AutoreleasingUnsafeMutablePointer<AnyObject?>?, for string: String, errorDescription error: AutoreleasingUnsafeMutablePointer<NSString?>?) -> Bool
```

## Parameters

- `obj`: An output parameter. If overridden, this parameter should contain the object created from the provided string.
- `string`: A string representation of the object.
- `error`: An output parameter. If overridden, this parameter should contain a description of any errors that occur. If you do not want to receive error messages, set this parameter to `NULL`.

## Return Value

[`true`](../../swift/true.md) if the conversion from string was successful; otherwise, [`false`](../../swift/false.md).

## Discussion

You can override this method in a subclass. For more information, see [`Formatter`](../formatter.md).

## See Also

### Related Documentation

- [`getObjectValue(_:for:errorDescription:)`](../formatter/getobjectvalue(__for_errordescription_)~e58dd2.md) — The default implementation of this method raises an exception.

### Formatting Mass Strings

- [`isForPersonMassUse`](isforpersonmassuse.md) — A Boolean value that indicates whether the resulting string represents a person’s mass.
- [`numberFormatter`](numberformatter.md) — The number formatter used to format the numbers in a mass strings.
- [`string(fromKilograms:)`](string(fromkilograms_)~aebf2b.md) — Returns a mass string for the provided value.
- [`string(fromValue:unit:)`](string(fromvalue_unit_)~095972.md) — Returns a properly formatted mass string for the given value and unit.
- [`unitString(fromKilograms:usedUnit:)`](unitstring(fromkilograms_usedunit_)~b5151a.md) — Returns the unit string for the provided value.
- [`unitString(fromValue:unit:)`](unitstring(fromvalue_unit_)~c9026d.md) — Returns the unit string based on the provided value and unit.
- [`unitStyle`](unitstyle.md) — The unit style used by this formatter.
