---
title: "NSUbiquitousKeyValueStore"
path: /documentation/foundation/nsubiquitouskeyvaluestore
url: https://developer.apple.com/documentation/foundation/nsubiquitouskeyvaluestore
kind: class
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+"
---

# NSUbiquitousKeyValueStore

*Class*

An iCloud-based container of key-value pairs you share among instances of your app running on a person’s devices.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+

```swift
class NSUbiquitousKeyValueStore
```

## Overview

Use the shared `NSUbiquitousKeyValueStore` object to store settings, configuration information, and app-specific data in a person’s iCloud account and share it among instances of your app running on all of the person’s devices. The object stores a dictionary of key-value pairs that you provide, and propagates that data to devices with the same Apple account. Sharing data among different devices gives you a way to coordinate your app’s behavior on those devices. For example, a textbook app might save the current page number on someone’s iPhone so that the person can continue reading from the same place on their other devices.

> **Important**
>
> Don’t store personal or sensitive information in the key-value store. The system stores the information on disk in an unencrypted format. Store personal or sensitive information in the person’s Keychain instead.

Each app has a single iCloud key-value store object, which you retrieve from the [`default`](nsubiquitouskeyvaluestore/default.md) class property. Use this same object throughout your app to read and write values. Don’t subclass `NSUbiquitousKeyValueStore`.

> **Note**
>
> To use this object, you must distribute your app through the App Store or Mac App Store, and you must request the [iCloud key-value store entitlement](../bundleresources/entitlements/com.apple.developer.ubiquity-kvstore-identifier.md) in your Xcode project.

The keys in the iCloud key-value store identify the item and its purpose in your app, and the value is a data object you use to implement the corresponding behavior in your app. Values must be property list types such as [`Int64`](../swift/int64.md), [`Float`](../swift/float.md), [`Double`](../swift/double.md), [`Bool`](../swift/bool.md), [`String`](../swift/string.md), [`NSNumber`](nsnumber.md), [`Date`](date.md), [`Array`](../swift/array.md), or [`Dictionary`](../swift/dictionary.md). To include other types of objects in the key-value store, archive them to a [`Data`](data.md) object first and store that object instead. Prefer simple types over custom objects whenever possible.

When you write a new value, the iCloud key-value store saves it in memory initially and writes it to disk asynchronously later. If the device doesn’t have an active Apple account, the changes remain only on the current device. When the person signs into their account, the system forwards any changes to the iCloud server and reconciles the values there with the local ones. As you make more changes, the system keeps the local and server-based copies of the data synchronized, updating each one at appropriate times.

When a value changes on one device, iCloud forwards that change to the person’s other devices. If your app is running on one of those other devices, the system posts [`didChangeExternallyNotification`](nsubiquitouskeyvaluestore/didchangeexternallynotification.md) to report the change. Register for that notification to keep all instances of your app in sync.

When designing the keys and values you intend to save for your app, consider the following size limitations:

- Your app can have no more than 1024 keys in the iCloud key-value store.
- The total amount of available storage space for all values is 1 megabyte.
- The maximum size for a single value is 1 megabyte. Therefore, if you associate 1 megabyte of data with a single key, you can’t write other keys to the store.
- The maximum length for each key string is 128 characters using the UTF-16 encoding. Key strings don’t count against the 1 megabyte quota for values.

If you exceed any of the prescribed limits during a write operation, the operation fails and the system doesn’t add the keys or values to the store. If a key string exceeds the maximum length, the system raises an exception. If a write operation would exceed your app’s quota, the system posts [`didChangeExternallyNotification`](nsubiquitouskeyvaluestore/didchangeexternallynotification.md) notification with the change reason set to [`NSUbiquitousKeyValueStoreQuotaViolationChange`](nsubiquitouskeyvaluestorequotaviolationchange.md).

## Topics

### Getting the shared instance

- [`default`](nsubiquitouskeyvaluestore/default.md) — The shared iCloud key-value store object.

### Getting values

- [`bool(forKey:)`](nsubiquitouskeyvaluestore/bool(forkey_)~5edbee.md) — Returns the Boolean value associated with the specified key.
- [`double(forKey:)`](nsubiquitouskeyvaluestore/double(forkey_)~860a53.md) — Returns the double value associated with the specified key.
- [`longLong(forKey:)`](nsubiquitouskeyvaluestore/longlong(forkey_)~7bdc31.md) — Returns the 64-bit integer value associated with the specified key.
- [`string(forKey:)`](nsubiquitouskeyvaluestore/string(forkey_)~a03452.md) — Returns the string associated with the specified key.
- [`data(forKey:)`](nsubiquitouskeyvaluestore/data(forkey_)~5b1cbb.md) — Returns the data object associated with the specified key.
- [`object(forKey:)`](nsubiquitouskeyvaluestore/object(forkey_)~d522e8.md) — Returns the object associated with the specified key.
- [`array(forKey:)`](nsubiquitouskeyvaluestore/array(forkey_)~2290ec.md) — Returns the array associated with the specified key.
- [`dictionary(forKey:)`](nsubiquitouskeyvaluestore/dictionary(forkey_)~a6589b.md) — Returns the dictionary object associated with the specified key.
- [`dictionaryRepresentation`](nsubiquitouskeyvaluestore/dictionaryrepresentation.md) — A dictionary with all of the key-value pairs in the iCloud key-value store.

### Setting values

- [`set(_:forKey:)`](nsubiquitouskeyvaluestore/set(__forkey_)-8o8mq~5e11c9.md) — Sets the value of the specified key to a Boolean value.
- [`set(_:forKey:)`](nsubiquitouskeyvaluestore/set(__forkey_)-1xml0~242f07.md) — Sets the value of the specified key to a double value.
- [`set(_:forKey:)`](nsubiquitouskeyvaluestore/set(__forkey_)-7tt20~2d9ed2.md) — Sets the value of the specified key to a 64-bit integer value.
- [`set(_:forKey:)`](nsubiquitouskeyvaluestore/set(__forkey_)-2rlp~4f4c15.md) — Sets the value of the specified key to a string value.
- [`set(_:forKey:)`](nsubiquitouskeyvaluestore/set(__forkey_)-3ga7z~14ccdb.md) — Sets the value of the specified key to a data object.
- [`set(_:forKey:)`](nsubiquitouskeyvaluestore/set(__forkey_)-9e3de~fb19e1.md) — Sets the value of the specified key to a property list object.
- [`set(_:forKey:)`](nsubiquitouskeyvaluestore/set(__forkey_)-40a8f~7ae771.md) — Sets the value of the specified key to an array of property list objects.
- [`set(_:forKey:)`](nsubiquitouskeyvaluestore/set(__forkey_)-9vmlm~c57c92.md) — Sets the value of the specified key to a dictionary of property list objects.

### Synchronizing the in-memory cache with iCloud

- [`synchronize()`](nsubiquitouskeyvaluestore/synchronize().md) — Synchronizes the in-memory keys and values with the ones stored in iCloud.

### Removing keys

- [`removeObject(forKey:)`](nsubiquitouskeyvaluestore/removeobject(forkey_)~26fb62.md) — Removes the value for the specified key from the iCloud key-value store.

### Detecting changes to values

- [`didChangeExternallyNotification`](nsubiquitouskeyvaluestore/didchangeexternallynotification.md) — Posted when the value of one or more keys changes due to incoming data from iCloud.
- [`NSUbiquitousKeyValueStoreChangeReasonKey`](nsubiquitouskeyvaluestorechangereasonkey.md) — A key that indicates the reason why the key-value store changed.
- [`NSUbiquitousKeyValueStoreChangedKeysKey`](nsubiquitouskeyvaluestorechangedkeyskey.md) — A key that indicates which keys changed in the iCloud key-value store.
- [`NSUbiquitousKeyValueStoreServerChange`](nsubiquitouskeyvaluestoreserverchange.md) — A constant that indicates a value changed in iCloud.
- [`NSUbiquitousKeyValueStoreInitialSyncChange`](nsubiquitouskeyvaluestoreinitialsyncchange.md) — A constant that indicates the initial attempt to load keys and values from iCloud is in progress.
- [`NSUbiquitousKeyValueStoreQuotaViolationChange`](nsubiquitouskeyvaluestorequotaviolationchange.md) — A constant that indicates an attempt to write data exceeded the quota limits.
- [`NSUbiquitousKeyValueStoreAccountChange`](nsubiquitouskeyvaluestoreaccountchange.md) — A constant that indicates the current Apple account changed.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### App Preferences

- [Synchronizing App Preferences with iCloud](synchronizing-app-preferences-with-icloud.md) — Store app preferences in iCloud and share them among instances of your app running on a user’s connected devices.
