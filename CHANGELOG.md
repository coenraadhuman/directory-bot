# Changelog

## [1.1.2](https://github.com/coenraadhuman/directory-bot/compare/1.1.1...1.1.2) (2026-12-25)

### Bug Fixes

* report failed syncs in the exit code, make moves atomic and quieten logs ([3650592](https://github.com/coenraadhuman/directory-bot/commit/3650592963a4b267d82bedde4834e20bc99168f2))

## [1.1.1](https://github.com/coenraadhuman/directory-bot/compare/1.1.0...1.1.1) (2026-12-25)

### Bug Fixes

* prevent truncated moves, link loss on an unmounted source and silent misconfiguration ([e00bfea](https://github.com/coenraadhuman/directory-bot/commit/e00bfeabf6bdbd19fb6c77538efddeddd3674353))

## [1.1.0](https://github.com/coenraadhuman/directory-bot/compare/1.0.0...1.1.0) (2026-12-24)

### ⚠ BREAKING CHANGES

* remove filebot integration

### Features

* remove filebot integration ([d9e629a](https://github.com/coenraadhuman/directory-bot/commit/d9e629a41e971f6fdab121f6939c8e812921d6b4))

### Continuous Integration

* release with semantic-release ([1850f70](https://github.com/coenraadhuman/directory-bot/commit/1850f701b270b1ac297caa92e1ffe1551e72c3c7))

<table>
  <thead>
    <tr>
      <th>Version</th>
      <th>Commit Type</th>
      <th>Description</th>
      <th>Breaking Change</th>
      <th>Deprecation</th>
      <th>Author</th>
      <th>Committer</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td colspan="7"><em><strong>Unreleased</strong></em>
    </tr>
    <tr>
      <td>1.0.0</td>
      <td>Feature</td>
      <td>Rust rewrite.</td>
      <td>X</td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.15.0</strong></em></td>
    </tr>
    <tr>
      <td>0.15.0</td>
      <td>Feature</td>
      <td>Skip file extensions database usage for previously renamed file.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.14.0</strong></em></td>
    </tr>
    <tr>
      <td>0.14.0</td>
      <td>Feature</td>
      <td>Ensure filebot is activated.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.13.0</strong></em></td>
    </tr>
    <tr>
      <td>0.13.0</td>
      <td>Feature</td>
      <td>Improved integration with filebot for media renames feature.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.12.0</strong></em></td>
    </tr>
    <tr>
      <td>0.12.0</td>
      <td>Feature</td>
      <td>Provide absolute file path for rename.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.11.2</strong></em></td>
    </tr>
    <tr>
      <td>0.11.2</td>
      <td>Fix</td>
      <td>Docker workflow.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.11.1</strong></em></td>
    </tr>
    <tr>
      <td>0.11.1</td>
      <td>Fix</td>
      <td>Missing filebot package from filebot container.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.11.0</strong></em></td>
    </tr>
    <tr>
      <td>0.11.0</td>
      <td>Feature</td>
      <td>Skip file option if rename failed.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.10.2</strong></em></td>
    </tr>
    <tr>
      <td>0.10.2</td>
      <td>Fix</td>
      <td>Checksum cosistency.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.10.1</strong></em></td>
    </tr>
    <tr>
      <td>0.10.1</td>
      <td>Fix</td>
      <td>Docker workflow.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.10.0</strong></em></td>
    </tr>
    <tr>
      <td>0.10.0</td>
      <td>Feature</td>
      <td>Improved docker image filebot image rename with bash script.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.9.5</strong></em></td>
    </tr>
    <tr>
      <td>0.9.5</td>
      <td>Fix</td>
      <td>Docker released images tags.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.9.4</strong></em></td>
    </tr>
    <tr>
      <td>0.9.4</td>
      <td>Fix</td>
      <td>Release draft.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.9.3</strong></em></td>
    </tr>
    <tr>
      <td>0.9.3</td>
      <td>Fix</td>
      <td>Release draft.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.9.2</strong></em></td>
    </tr>
    <tr>
      <td>0.9.2</td>
      <td>Fix</td>
      <td>Variable substitution for release trigger.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.9.1</strong></em></td>
    </tr>
    <tr>
      <td>0.9.1</td>
      <td>Fix</td>
      <td>Trigger release url.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.9.0</strong></em></td>
    </tr>
    <tr>
      <td>0.9.0</td>
      <td>Feature</td>
      <td>Auto deploy.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.8.0</strong></em></td>
    </tr>
    <tr>
      <td>0.8.0</td>
      <td>Feature</td>
      <td>Auto release.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.7.0</strong></em></td>
    </tr>
    <tr>
      <td>0.7.0</td>
      <td>Feature</td>
      <td>Handle file clashes from different sources.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.6.4</td>
      <td>CI</td>
      <td>Fix jar workflow.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td colspan="7"><em><strong>Release: 0.6.4</strong></em></td>
    </tr>
    <tr>
      <td>0.6.4</td>
      <td>CI</td>
      <td>Auto trigger docker and publish workflows.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.6.4</td>
      <td>CI</td>
      <td>Fix auto tag creation.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.6.4</td>
      <td>CI</td>
      <td>Test passing env variable.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.6.4</td>
      <td>CI</td>
      <td>Test passing env variable.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.6.4</td>
      <td>CI</td>
      <td>Test passing env variable.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.6.4</td>
      <td>Fix</td>
      <td>Invalid yaml.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.6.3</td>
      <td>Fix</td>
      <td>Tagging.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.6.2</td>
      <td>CI</td>
      <td>Auto tag after version calc and repo update.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.6.2</td>
      <td>Fix</td>
      <td>Repository clone and version set.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.6.1</td>
      <td>Fix</td>
      <td>Gradle shadow jar configuration.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.6.0</td>
      <td>Feature</td>
      <td>Github actions for building docker and jar.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.5.0</td>
      <td>Feature</td>
      <td>Docker.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.4.1</td>
      <td>Documentation</td>
      <td>Update feature set.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.4.0</td>
      <td>Feature</td>
      <td>Move unexpected target files to source directory.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.3.0</td>
      <td>Feature</td>
      <td>Execution manager.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.2.2</td>
      <td>Refactor</td>
      <td>Class loader.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.2.1</td>
      <td>Refactor</td>
      <td>Start with domains.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.2.0</td>
      <td>Feature</td>
      <td>Directory input as properties notes on process.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
    <tr>
      <td>0.1.0</td>
      <td>Feature</td>
      <td>Initial project setup.</td>
      <td> </td>
      <td> </td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
      <td><a href="mailto:coenraad.human@proton.me">Coenraad Human</a></td>
    </tr>
  </tbody>
</table>
