---
title: "storedValue(forKey:)"
path: /documentation/objectivec/nsobject-swift.class/storedvalue(forkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/storedvalue(forkey:)
kind: method
module: Objective-C Runtime
platforms: "iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# storedValue(forKey:)

*Instance Method*

Returns the property identified by a given key.

**Availability:** iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func storedValue(forKey key: String) -> Any?
```

## Discussion

This method is used when the value is retrieved for storage in an object store (generally, this storage is ultimately in a database) or for inclusion in a snapshot. The default implementation is similar to the implementation of [`value(forKey:)`](value(forkey_)~1e7783.md), but it resolves `key` with a different method/instance variable search order:

1. Searches for a private accessor method based on `key` (a method preceded by an underbar). For example, with a `key` of “lastName”, [`storedValue(forKey:)`](storedvalue(forkey_)~c5b3a1.md) looks for a method named `_getLastName` or `_lastName`.
2. If a private accessor is not found, searches for an instance variable based on `key` and returns its value directly. For example, with a `key` of “lastName”, [`storedValue(forKey:)`](storedvalue(forkey_)~c5b3a1.md) looks for an instance variable named `_lastName` or `lastName`.
3. If neither a private accessor nor an instance variable is found, [`storedValue(forKey:)`](storedvalue(forkey_)~c5b3a1.md) searches for a public accessor method based on `key`. For the `key` “lastName”, this would be `getLastName` or `lastName`.
4. If `key` is unknown, [`storedValue(forKey:)`](storedvalue(forkey_)~c5b3a1.md) calls [`handleTakeValue(_:forUnboundKey:)`](handletakevalue(__forunboundkey_)~5bda10.md).

This different search order allows an object to bypass processing that is performed before returning a value through a public API. However, if you always want to use the search order in [`value(forKey:)`](value(forkey_)~1e7783.md), you can implement the class method [`useStoredAccessor()`](usestoredaccessor().md) to return [`NO`](../no.md). And as with [`value(forKey:)`](value(forkey_)~1e7783.md), you can prevent direct access of an instance variable with the class method [`accessInstanceVariablesDirectly`](accessinstancevariablesdirectly.md).

## See Also

### Deprecated Methods

- [`accessibilityAttributeNames()`](accessibilityattributenames().md) — Returns an array of attribute names supported by the receiver. *(deprecated)*
- [`accessibilityAttributeValue(_:)`](accessibilityattributevalue(__)~a5d654.md) — Returns the value of the specified attribute in the receiver. *(deprecated)*
- [`accessibilityAttributeValue(_:forParameter:)`](accessibilityattributevalue(__forparameter_)~02656c.md) — Returns the value of the receiver’s parameterized attribute corresponding to the specified attribute name and parameter. *(deprecated)*
- [`accessibilityActionDescription(_:)`](accessibilityactiondescription(__)~78337e.md) — Returns a localized description of the specified action. *(deprecated)*
- [`accessibilityActionNames()`](accessibilityactionnames().md) — Returns an array of action names supported by the accessibility element. *(deprecated)*
- [`accessibilityArrayAttributeCount(_:)`](accessibilityarrayattributecount(__)~c8e341.md) — Returns the count of the specified accessibility array attribute. *(deprecated)*
- [`accessibilityArrayAttributeValues(_:index:maxCount:)`](accessibilityarrayattributevalues(__index_maxcount_)~1b64ae.md) — Returns a subarray of values of an accessibility array attribute. *(deprecated)*
- [`accessibilityIndex(ofChild:)`](accessibilityindex(ofchild_)~9d074b.md) — Returns the index of the specified accessibility child in the parent. *(deprecated)*
- [`accessibilityIsAttributeSettable(_:)`](accessibilityisattributesettable(__)~ee8df6.md) — Returns a Boolean value that indicates whether the value for the specified attribute in the receiver can be set. *(deprecated)*
- [`accessibilityIsIgnored()`](accessibilityisignored().md) — Returns a Boolean value indicating whether the receiver should be ignored in the parent-child accessibility hierarchy. *(deprecated)*
- [`accessibilityParameterizedAttributeNames()`](accessibilityparameterizedattributenames().md) — Returns a list of parameterized attribute names supported by the receiver. *(deprecated)*
- [`accessibilityPerformAction(_:)`](accessibilityperformaction(__)~9886d4.md) — Performs the action associated with the specified action. *(deprecated)*
- [`accessibilitySetOverrideValue(_:forAttribute:)`](accessibilitysetoverridevalue(__forattribute_)~d87fa0.md) — Overrides the specified attribute in the receiver or adds it if it does not exist, and sets its value to the specified value. *(deprecated)*
- [`accessibilitySetValue(_:forAttribute:)`](accessibilitysetvalue(__forattribute_)~aecdda.md) — Sets the value of the specified attribute in the receiver to the specified value. *(deprecated)*
- [`fileManager(_:shouldProceedAfterError:)`](filemanager(__shouldproceedaftererror_)~d78daa.md) — An `NSFileManager` object sends this message to its handler for each error it encounters when copying, moving, removing, or linking files or directories. *(deprecated)*
