# api

## Unreleased

### Patch Changes

- Show the Playwright trace and screenshot evidence slots as `not_applicable` for flows without browser steps.

## 0.1.7

### Patch Changes

- [#83](https://github.com/tupe12334/fideslayer/pull/83) [`bdb69e4`](https://github.com/tupe12334/fideslayer/commit/bdb69e417ed8ce1925a7816505759279b2a08f3f) Thanks [@tupe12334](https://github.com/tupe12334)! - Treat completed runtime-manager container results as Docker-backed runs so release review pages do not show Kubernetes adapter unavailable noise.

## 0.1.6

### Patch Changes

- [#63](https://github.com/tupe12334/fideslayer/pull/63) [`a69be3a`](https://github.com/tupe12334/fideslayer/commit/a69be3a572882c4f8a8a6eebd56ce61d7f03651f) Thanks [@tupe12334](https://github.com/tupe12334)! - Map dogfood environments to initial prompts and pass the selected environment into runs.

- [#72](https://github.com/tupe12334/fideslayer/pull/72) [`1ea4969`](https://github.com/tupe12334/fideslayer/commit/1ea49694f4fd47fe98e56fa96855d37cb373585c) Thanks [@tupe12334](https://github.com/tupe12334)! - Reject invalid predefined environment settings instead of silently dropping blank keys or prompts.

- [#66](https://github.com/tupe12334/fideslayer/pull/66) [`9dce22f`](https://github.com/tupe12334/fideslayer/commit/9dce22f60c43a12eca304993c57d6e76f9cb4e0b) Thanks [@tupe12334](https://github.com/tupe12334)! - Show structured Agent Report answers before runtime debug text and keep container output out of the primary report.

- [#70](https://github.com/tupe12334/fideslayer/pull/70) [`b7edf2a`](https://github.com/tupe12334/fideslayer/commit/b7edf2a2089bd51838025aa95dd737da51a97f2b) Thanks [@tupe12334](https://github.com/tupe12334)! - Show Docker-backed runs as not applicable for Kubernetes adapter status.

- [#69](https://github.com/tupe12334/fideslayer/pull/69) [`a06478c`](https://github.com/tupe12334/fideslayer/commit/a06478ce9027ce37fb1b2df2691982da24988576) Thanks [@tupe12334](https://github.com/tupe12334)! - Persist predefined dogfood environment prompts in server settings.
