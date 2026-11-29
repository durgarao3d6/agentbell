# Academy ignore rules

## 1. Introduction
An ignore file tells Git which untracked files to leave out of routine status and staging. AgentBell uses this for generated output such as a generated documentation search index.

## 2. History and evolution
Version-control systems developed ignore patterns to keep local and generated files out of revision history. Git supports repository rules and workstation-specific rules.

## 3. Prerequisites
Learn the Git working tree, index and tracked versus untracked paths. Create an empty file and inspect it with `git status --short`.

## 4. Mental model
Git matches patterns against candidate paths. An ignored path already in the index remains tracked.

## 5. Broader perspectives
Build systems distinguish inputs and outputs explicitly. Ignore rules complement that distinction for repository operations.

## 6. AgentBell context
This file excludes local Node dependencies, the built distribution and the generated chapters index from ordinary staging. Dependency lockfiles are tracked build inputs.

## 7. Configuration walkthrough
Rules are evaluated relative to the directory of the ignore file. A trailing slash matches a directory. A pattern containing a slash matches a path relative to the ignore file. Wildcards match generated files sharing a suffix.

## 8. Alternatives and trade-offs
Use a local Git exclude file for workstation-specific scratch files. Share rules when contributors generate the same paths.

## 9. Production engineering
Use separate secret protection and release review. Git permits forced staging and still tracks files that were previously committed.

## 10. Testing and debugging
Run `git check-ignore -v` with the path to a generated documentation search index. Confirm the printed file and pattern. Use `git ls-files` to investigate an already tracked path.

## 11. Independent exercises
Predict matches for a bare directory name and a path with a slash. Implement ignore rules for a new project, debug an unexpected match and transfer the approach to a build artifact folder.

## 12. References
Suggested reading, link unchecked: [gitignore reference](https://git-scm.com/docs/gitignore) for pattern syntax and precedence.

## 13. Self-assessment
Explain why the lockfile belongs in Git, how to identify the rule that hid a file and how tracked files behave.
