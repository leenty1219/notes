---
title: "init(id:userName:email:fullName:collections:items:)"
path: /documentation/authenticationservices/asimportableaccount/init(id:username:email:fullname:collections:items:)
url: https://developer.apple.com/documentation/authenticationservices/asimportableaccount/init(id:username:email:fullname:collections:items:)
kind: init
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# init(id:userName:email:fullName:collections:items:)

*Initializer*

Creates an account instance from its required and optional properties.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
init(id: Data, userName: String, email: String, fullName: String? = nil, collections: [ASImportableCollection], items: [ASImportableItem])
```

## Parameters

- `id`: A unique identifier for the account.
- `userName`: The username associated with the account.
- `email`: The email address associated with the account.
- `fullName`: The full name of the account owner, if provided.
- `collections`: An array of [`ASImportableCollection`](../asimportablecollection.md) instances to store in the account.
- `items`: An array of [`ASImportableItem`](../asimportableitem.md) instances to store in the account.
