---
title: "Code Signing Information Flags"
path: /documentation/security/code-signing-information-flags
url: https://developer.apple.com/documentation/security/code-signing-information-flags
kind: collectionGroup
module: Security
---

# Code Signing Information Flags

*API Collection*

Use these supplemental flags to retrieve signing information.

## Overview

Use these constants with the [`SecCodeCopySigningInformation(_:_:_:)`](seccodecopysigninginformation(______)~ff38b3.md) function to specify what type of information to return. See [Signing Information Dictionary Keys](signing-information-dictionary-keys.md) for more information about the information returned.

## Topics

### Constants

- [`kSecCSInternalInformation`](kseccsinternalinformation.md) — Internal code signing information.
- [`kSecCSSigningInformation`](kseccssigninginformation.md) — Cryptographic signing information.
- [`kSecCSRequirementInformation`](kseccsrequirementinformation.md) — Code requirements—including the designated requirement—embedded in the code.
- [`kSecCSDynamicInformation`](kseccsdynamicinformation.md) — Dynamic validity information about running code.
- [`kSecCSContentInformation`](kseccscontentinformation.md) — More information about the file system contents making up the signed code on disk.
- [`kSecCSSkipResourceDirectory`](kseccsskipresourcedirectory.md) — Suppress validating the resource directory.
- [`kSecCSCalculateCMSDigest`](kseccscalculatecmsdigest.md)
