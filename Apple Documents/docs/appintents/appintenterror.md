---
title: "AppIntentError"
path: /documentation/appintents/appintenterror
url: https://developer.apple.com/documentation/appintents/appintenterror
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# AppIntentError

*Structure*

An error that indicates a problem occurred while performing an app intent.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct AppIntentError
```

## Overview

When your app intent encounters an error during execution, throw an `AppIntentError` to communicate structured failure information to the system. Apple Intelligence, Siri, and Shortcuts use this information to determine the appropriate response — such as prompting a person, retrying the operation, or reporting the failure.

You can create an `AppIntentError` in several ways:

- **Predefined errors**: Use values from [`AppIntentError.PermissionRequired`](appintenterror/permissionrequired.md), [`AppIntentError.UserActionRequired`](appintenterror/useractionrequired.md), or [`AppIntentError.Unrecoverable`](appintenterror/unrecoverable.md) for common failure scenarios that the system already knows how to handle.
- **Wrapping a custom error**: If your error type conforms to [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md), pass it to [`init(wrapping:)`](appintenterror/init(wrapping_)-2lmed~e6247d.md) to provide a localized description.
- **Description string**: Create an error with a localized description directly from a [`LocalizedStringResource`](../foundation/localizedstringresource.md) and pass it to [`init(description:)`](appintenterror/init(description_)~994780.md).

The recommended approach for most apps is to define an error enumeration that conforms to [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) and throw it from your intent’s [`perform()`](appintent/perform().md) method. The framework automatically wraps conforming errors into an `AppIntentError` with the localized description you provide.

## Topics

### Getting the error codes

- [`restartPerform`](appintenterror/restartperform.md)

### Initializers

- [`init(description:)`](appintenterror/init(description_)~994780.md) — Creates an error with a localized description.
- [`init(predefinedError:description:)`](appintenterror/init(predefinederror_description_)~db3dff.md) — Creates an error from a predefined error with a custom localized description.
- [`init(wrapping:)`](appintenterror/init(wrapping_)-2lmed~e6247d.md) — Creates an error from a custom app intent convertible value.
- [`init(wrapping:)`](appintenterror/init(wrapping_)-4967l~c273be.md) — Creates an error by wrapping an existing localized error.

### Enumerations

- [`AppIntentError.PermissionRequired`](appintenterror/permissionrequired.md) — Errors that indicate the app doesn’t have the required permission to perform an action.
- [`AppIntentError.Unrecoverable`](appintenterror/unrecoverable.md) — Unknown or unrecoverable errors that might have occurred due to either a system or user error.
- [`AppIntentError.UserActionRequired`](appintenterror/useractionrequired.md) — Errors that represent a state where a person needs to respond to successfully complete the action.

### Default Implementations

- [CustomLocalizedStringResourceConvertible Implementations](appintenterror/customlocalizedstringresourceconvertible-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`CustomAppIntentErrorConvertible`](customappintenterrorconvertible.md) — A type that the system automatically converts to an app intent error.
