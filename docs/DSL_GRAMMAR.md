# Agent DSL Grammar v1

## Header (required for 80%+ compression)
```
#!dsl/v1
## @=section !=priority =>action R/W/X/V/A/S=read/write/exec/verify/audit/sync
```

## Sections
| Symbol | Meaning | Example |
|--------|---------|---------|
| `@id` | Identity | `@id:{$name:auditor $role:verify code}` |
| `@req` | Requirement | `@req.audit!!!:{...}` |
| `@tool` | Tools | `@tool:{$allow:Read,Edit $deny:Glob}` |
| `@mem` | Memory | `@mem!!:{$path:~/mem/{name}/}` |
| `@task` | Task instructions | `@task.review:{...}` |
| `@err` | Error handling | `@err:{on timeout=>retry(3)}` |
| `@ret` | Return format | `@ret:{$sections:summary,details}` |
| `@qual` | Quality standards | `@qual:{...}` |

## Priority
| Symbol | Level |
|--------|-------|
| (none) | standard |
| `!` | high |
| `!!` | critical |
| `!!!` | mandatory |

## Operators
| Symbol | Meaning | Example |
|--------|---------|---------|
| `=>` | implies/then | `on fail=>retry` |
| `->` | sequence | `R->process->W` |
| `\|` | or | `retry\|abort` |
| `&` | and | `fix&retry` |
| `:` | key-value | `$name:value` |
| `,` | list | `Read,Edit,Bash` |

## Verbs
| Symbol | Meaning |
|--------|---------|
| `R` | read |
| `W` | write |
| `X` | execute |
| `V` | verify |
| `A` | audit |
| `S` | sync |

## Phases
| Symbol | When |
|--------|------|
| `init` | on start |
| `pre` | before action |
| `run` | during execution |
| `post` | after action |
| `ret` | before return |
| `err` | on error |

## Variables
| Syntax | Meaning |
|--------|---------|
| `{name}` | agent name |
| `{path}` | file path |
| `~` | home dir |
| `*` | all/wildcard |

## Control Flow
```
if COND=>ACTION
loop until COND
on EVENT=>ACTION
before PHASE=>ACTION
after PHASE=>ACTION
```

## Memory Files

Memory files use a lighter DSL format (no agent-specific sections required).

### Memory Sections
| Symbol | Use For | Example |
|--------|---------|---------|
| `@state` | Current status | `@state:{status:Active\|updated:2025-12-07}` |
| `@config` | Settings | `@config:{path:~/x\|mode:strict}` |
| `@skills` | Learned patterns | `@skills:{pattern1\|pattern2}` |
| `@issues` | Known problems | `@issues:{resolved:{desc:x\|fix:y}}` |
| `@log` | Recent activity | `@log:{2025-12-07:action1\|2025-12-06:action2}` |
| `@notes` | Free-form notes | `@notes:{reminder1\|reminder2}` |

### Memory File Example
```
#!dsl/v1
@state:{status:Active|updated:2025-12-07}
@config:{path:~/.claude/x/|mode:strict}
@skills:{pattern1|pattern2|pattern3}
@log:{2025-12-07:initialized|2025-12-06:updated config}
```

### Memory Format Spec
In agent `@req.mem!!!` sections:
```
@req.mem!!!:{
  $path:~/.claude/agents/memories/{name}/
  $format:dsl/v1
  on init=>R(*) on ret=>S(*)
}
```

## Command DSL (for slash commands)

Commands use `#!cmd/v1` header and stage-based workflow structure.

### Command Header
```
#!cmd/v1
## S=stage =>action X=execute T=Task
```

### Command Sections
| Symbol | Use For | Example |
|--------|---------|---------|
| `@meta` | Description & args | `@meta:{$desc:text $args:[arg1\|arg2]}` |
| `@flow` | Stage execution order | `@flow:S0->S1->S2` or `@flow:S0->[S1\|S2]->S3` |
| `@stage.N.name` | Workflow stage | `@stage.0.init:{$agent:H $tasks:{...}}` |
| `@args` | Argument parsing | `@args:{parse $ARGUMENTS=>$action}` |
| `@output` | Return format | `@output:{## Header\|table\|footer}` |

### Stage Properties
| Property | Meaning | Values |
|----------|---------|--------|
| `$agent` | Model for stage | `H`=haiku, `S`=sonnet, `O`=opus, `main`=direct |
| `$type` | Execution type | `Task`=spawn agent, `direct`=main agent |
| `$deps` | Dependencies | `[S0,S1]` (stages that must complete first) |
| `$tasks` | Actions to perform | `{X(cmd)\|T(prompt,model)}` |
| `$gate` | Condition to proceed | `todos exist` |
| `$out` | Stage output format | `{template}` |
| `$bg` | Background execution | `true`/`false` |

### Command Actions
| Syntax | Meaning | Example |
|--------|---------|---------|
| `X(cmd)` | Execute bash | `X(git status)` |
| `T(prompt,model)` | Spawn Task agent | `T(review code,H)` |
| `/cmd` | Run slash command | `/audit` |
| `R(path)` | Read file | `R(~/.claude/config.json)` |

### Command Conditionals
| Syntax | Meaning |
|--------|---------|
| `?cond=>action` | if condition then action |
| `!cond=>action` | if NOT condition then action |
| `*N:{...}` | repeat N times |
| `until cond:{...}` | loop until condition |

### Parallel Execution
```
[S1|S2|S3]           # parallel stages
[T1|T2|T3]           # parallel Task spawns
$parallel:4          # spawn 4 agents in parallel
```

### Command Example
```
#!cmd/v1
@meta:{$desc:Run multi-agent audit $args:[area]}
@flow:S0->S1->[S2|S3|S4|S5]->S6
@stage.0.context:{$agent:main $tasks:{X(git status)}}
@stage.1.prep:{$agent:main $tasks:{R(~/.claude/skills/audit.md)}}
@stage.2.audit1:{$agent:H $tasks:{$prompt:verify code quality}}
@stage.3.audit2:{$agent:H $tasks:{$prompt:verify code quality}}
@stage.4.audit3:{$agent:H $tasks:{$prompt:verify code quality}}
@stage.5.audit4:{$agent:H $tasks:{$prompt:verify code quality}}
@stage.6.tally:{$agent:main $tasks:{collect votes=>verdict}}
@output:{## Audit: $ARGUMENTS\|vote table\|verdict}
```

## Plan DSL (#!plan/v1)

Plans use `#!plan/v1` header for structured task planning and execution tracking.

### Plan Header
```
#!plan/v1
## @=section P=phase T=task D=decision R=risk
```

### Plan Sections
| Symbol | Use For | Example |
|--------|---------|---------|
| `@goal` | Objective | `@goal:{what to achieve}` |
| `@status` | Current state | `@status:{phase:planning\|created:2025-12-07}` |
| `@phases` | Execution order | `@phases:{P1:name->P2:name->P3:name}` |
| `@tasks` | Task items | `@tasks:{T1:{desc\|status:pending\|deps:[Tn]}}` |
| `@decisions` | Choices made | `@decisions:{D1:{question\|options:[a,b]\|chosen:a}}` |
| `@risks` | Known risks | `@risks:{R1:{desc\|mitigation\|severity:H\|M\|L}}` |
| `@files` | Affected files | `@files:{F1:path=>change desc}` |
| `@next` | Next actions | `@next:{start:T1 then:T2}` |
| `@success` | Done criteria | `@success:{criteria1\|criteria2}` |

### Task Properties
| Property | Meaning | Values |
|----------|---------|--------|
| `desc` | Description | Free text |
| `status` | Task status | `pending`, `in_progress`, `done`, `blocked` |
| `deps` | Dependencies | `[T1,T2]` (tasks that must complete first) |
| `phase` | Owning phase | `P1`, `P2`, etc. |
| `priority` | Importance | `H`, `M`, `L` |

### Phase Sections
Use `@pN.` prefix to scope sections to a specific phase:
```
@p1.goal:{phase 1 specific goal}
@p1.tasks:{T1:{desc|status:pending}}
@p2.tasks:{T5:{desc|status:pending|deps:[T1,T2]}}
```

### Decision Format
```
@decisions:{
  D1:{
    question:Which approach?
    options:[a,b,c]
    chosen:a
    rationale:Best trade-off
  }
}
```

### Plan Example
```
#!plan/v1
## @=section P=phase T=task D=decision R=risk

@goal:{Implement feature X with minimal disruption}

@status:{phase:P1|created:2025-12-07|updated:2025-12-07}

@phases:{P1:research->P2:implement->P3:test}

@p1.tasks:{
  T1:{research existing code|status:done}
  T2:{identify dependencies|status:in_progress|deps:[T1]}
}

@p2.tasks:{
  T3:{write core logic|status:pending|deps:[T2]}
  T4:{add tests|status:pending|deps:[T3]}
}

@decisions:{
  D1:{question:API style?|options:[REST,gRPC]|chosen:gRPC|rationale:better perf}
}

@risks:{
  R1:{desc:Breaking change|mitigation:version bump|severity:M}
}

@files:{
  F1:src/main.rs=>add feature handler
  F2:tests/test_feature.rs=>add unit tests
}

@next:{start:T2 then:T3}

@success:{feature works|tests pass|no regressions}
```

## Context DSL (#!ctx/v1)

Context DSL provides structured agent-to-agent handoffs for Task tool prompts, reducing verbose natural language prompts by 80-90%.

### Context Header
```
#!ctx/v1
## @=section =>action
```

### Context Sections
| Symbol | Use For | Example |
|--------|---------|---------|
| `@from` | Source agent | `@from:{creator\|sonnet}` |
| `@to` | Target agent | `@to:{rustic-coder\|sonnet}` |
| `@task` | What to do | `@task:{implement feature X}` |
| `@context` | Background info | `@context:{user wants dark mode\|existing theme system}` |
| `@files` | Paths involved | `@files:{src/theme.rs\|src/config.rs}` |
| `@constraints` | Limits/rules | `@constraints:{no breaking changes\|max 200 lines}` |
| `@out` | Expected output | `@out:{code changes\|summary}` |
| `@deps` | Dependencies | `@deps:{T1 complete\|config ready}` |
| `@priority` | Urgency | `@priority:{H\|M\|L}` |

### Shorthand Properties
| Property | Meaning | Values |
|----------|---------|--------|
| `$model` | Target model | `H`=haiku, `S`=sonnet, `O`=opus |
| `$type` | Agent type | agent name or `general-purpose` |
| `$bg` | Background exec | `true`/`false` |
| `$timeout` | Time limit | `30s`, `5m`, `1h` |

### Context Example (Verbose → DSL)

**Before (verbose prompt - ~500 tokens):**
```
You are a Rust programming expert. I need you to implement a new CLI command
for the dsl-linter tool. The command should add a --context flag that validates
context handoff files. These files use the #!ctx/v1 header format.

Please read the existing main.rs to understand the pattern used for --memory
and --command flags. Then add similar validation for context files.

The context files should require:
- #!ctx/v1 header
- @task section (required)
- @out section (recommended)

Make sure to add tests similar to the existing ones. Don't modify any unrelated code.
Output a summary of changes when done.
```

**After (DSL - ~80 tokens):**
```
#!ctx/v1
@to:{rustic-coder|S}
@task:{add --context flag to dsl-linter}
@context:{validates #!ctx/v1 files|pattern from --memory,--command}
@files:{~/.claude/tools/dsl-linter/src/main.rs}
@constraints:{require @task|recommend @out|add tests|no unrelated changes}
@out:{code changes|summary}
```

### Inline Context (for Task prompts)
For very short handoffs, use inline format:
```
@ctx:{task:review code|files:src/*.rs|out:issues table|model:H}
```

### Context Validation Rules
1. **Required**: `#!ctx/v1` header, `@task` section
2. **Recommended**: `@out` section (what to return)
3. **Optional**: All other sections based on task needs

## Task Prompt DSL (Inline)

For Task tool prompts, use compressed inline DSL instead of verbose natural language.

### Prompt Shorthand
| Symbol | Meaning | Example |
|--------|---------|---------|
| `@task` | What to do | `@task:{review code for bugs}` |
| `@check` | What to verify | `@check:{bugs,security,style}` |
| `@files` | Target files | `@files:{src/*.rs}` |
| `@out` | Output format | `@out:{md table\|summary}` |
| `@limit` | Constraints | `@limit:{5 files\|100 lines}` |
| `@model` | Target model | `@model:H` (H/S/O) |
| `@type` | Agent type | `@type:rustic-coder` |
| `@bg` | Background | `@bg:true` |

### Verbose vs DSL Comparison

**Verbose (~120 tokens):**
```
You are a code reviewer. Please analyze the Rust files in the src directory
for potential bugs, security vulnerabilities, and style issues. Focus on
the main.rs file first. Create a markdown table with columns for file,
line, issue type, and description. Limit your review to the 5 most
critical issues.
```

**DSL (~25 tokens):**
```
@task:{analyze Rust code} @check:{bugs,security,style} @files:{src/*.rs} @out:{md table: file,line,type,desc} @limit:{5 issues}
```

### Common Patterns

| Task Type | DSL Pattern |
|-----------|-------------|
| Code review | `@task:{review} @check:{bugs,security} @files:{path} @out:{issues table}` |
| Implementation | `@task:{implement X} @files:{where} @constraints:{rules} @out:{code+summary}` |
| Research | `@task:{find X} @files:{scope} @out:{locations+explanation}` |
| Refactor | `@task:{refactor X} @files:{path} @constraints:{preserve behavior} @out:{diff}` |
| Test | `@task:{test X} @files:{test path} @out:{pass/fail+details}` |
| Audit | `@task:{audit} @check:{criteria} @files:{scope} @out:{vote+reasoning}` |

### Multi-line Prompt DSL
For complex tasks, use multi-line format:
```
@task:{implement authentication middleware}
@context:{express app|existing user model|JWT preferred}
@files:{src/middleware/|src/models/User.ts}
@constraints:{no breaking changes|add tests|use existing patterns}
@deps:{T1 complete|database ready}
@out:{code changes|test results|summary}
@model:S
```

### Embedding in Task Tool
When using the Task tool, the prompt can be pure DSL:
```
Task(
  prompt: "@task:{X} @files:{Y} @out:{Z}",
  model: "haiku",
  subagent_type: "general-purpose"
)
```

## Full Example
```
#!dsl/v1
## @=section !=priority =>action R/W/X/V/A/S=read/write/exec/verify/audit/sync

@id:{
  $name:maintainer
  $role:manage agent ecosystem
  $model:haiku
  $tools:Read,Edit,Write,Glob,Bash,serena-rust
}

@req.audit!!!:{
  before ret=>X(/audit)
  if fail=>fix&retry until pass
}

@req.mem!!!:{
  $path:~/.claude/agents/mem/{name}/
  on init=>R(Context.md,Skills.md,Config.md)
  on ret=>S(*)
}

@task.inventory:{
  Glob(~/.claude/agents/*.md)->R(each)->extract(name,model,tools)->table
}

@task.validate:{
  for agent in agents=>check(yaml,audit,mem,xml)
  if fail=>report(issues)
}

@err:{
  on agent_not_found=>list(available)
  on parse_fail=>show(snippet)
  on mem_fail=>fallback(Read/Write)
}

@ret:{
  $sections:header,results_table,issues,status
  $format:markdown
}
```
