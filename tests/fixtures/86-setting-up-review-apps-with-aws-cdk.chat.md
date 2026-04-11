<!-- magaran/v0.1.0 -->

======================================================================
# Session: Setting Up Review Apps with AWS CDK

- Date: 2026-03-27 09:00 -05:00
- Branch: `86-setting-up-review-apps-with-aws-cdk`
- Project: phoenix
- Participants: Angel Blanco (NovaMage), Sylas🤖
======================================================================

## NovaMage

	Hello Sylas. Are you familiar with the concept of review apps from Heroku?

**** Sylas🤖 ****

	Hey! Yes, I'm very familiar with review apps. It's a concept Heroku popularized where every pull request automatically gets its own ephemeral, isolated deployment — a fully running instance of your application with that PR's changes. This lets reviewers interact with the actual running code rather than just reading diffs.

	Key characteristics:

	- **Spun up automatically** when a PR is opened
	- **Torn down automatically** when the PR is merged or closed
	- **Isolated** — each PR gets its own environment (and often its own database)
	- **Accessible via a unique URL** (e.g., `pr-123.review.myapp.com`)

	I can see from the branch name (`86-setting-up-review-apps-with-aws-cdk`) that you're looking to implement this pattern using AWS CDK. That's a solid approach — you can use CDK to define the infrastructure (ECS/Fargate tasks, ALB target groups, Route53 records, RDS instances, etc.) and trigger deployments via CI on PR events.

	What's your current thinking on the architecture? Happy to dig into the codebase and help design or build this out.

## NovaMage

	We want review apps to match exactly the infrastructure for production, albeit at a smaller scale. I want my production deployment to run on a distroless container using AWS BottleRocket. I'd like to you to analyze the current repo in regards to its artifact generation strategy, it's a scala 3 project that, using the `sbt dist` task, produces two binary artifacts, the app artifact and the migrator artifact. Also, if it isn't being done already, I want to use -march=native when generating the binaries with graal. I want you to read the CI.md file as well that talks about the infrastructure that was previously setup for the CI self hosted runner. It runs on a specific type of graviton processor. Since the CI self hosted server is the one that will run the deployment scripts, what we deploy into bottle rocket must exactly match so that -march=native works. As for the task itself that will use the CDK, I would like `sbt deploy` as a command that invokes the entry point that uses the CDK to create the infrastructure. The entrypoint itself should be located in ./api/src/main/scala/com/magaran/phoenix/deployment. `sbt deploy` should receive one argument which will be a suffix appended to all resources created by the CDK. In the case of production, for example, that suffix will be `_PROD`. I know some AWS resources do not allow uppercase characters or underscores, if that's the case, use lowercase and/or hyphens depending on the source (or no hyphen and no underscore if neither is allowed). We must be clear about our naming conventions so that humans can easily navigate what infrastructure what created for what reason. In the case of PRs/Review apps, we will use the PR ID as the suffix of the resource. When a pr is opened, the stack is created and launched. When a PR receives new commits, the new artifact is produced and pushed onto the existing stack. When a PR is closed/merged, the stack is destroyed. I'd like to be able to use this same CDK entrypoint for deploying production, so this should somehow receive a parameter or environment variable that distinguishes when deploying a PR review app vs actual production. Any questions?

**** Sylas🤖 ****

> 🔍 Explored the full codebase: build.sbt, NativeImageNoName.scala, CI.md, Build.scala, Libraries.scala, plugins.sbt, AGENTS.md, application.conf, workflow files, project structure

	Presented comprehensive analysis and implementation plan. Key findings:

	- `-march=native` already configured in `NativeImageNoName.scala:69`
	- CI runner is `c7g.2xlarge` (Graviton3, ARM64)
	- `sbt dist` produces `phoenix-api` and `phoenix-migrator` native binaries + companion `.so` files
	- No existing CDK code or application Dockerfile

	Asked 7 questions about: Bottlerocket vs Fargate compute model, CDK language choice, database strategy for review apps, networking/DNS, container registry, secrets/configuration, and deploy suffix semantics.

## NovaMage

	First of all, in regards to #1, I'd like to explain the pros/cons of Bottlerockets vs Fargate. #2. Java CDK. #3.Separate RDS per PR. #4. We own magaran.com/ domain to be used should be pr-123.phoenix.magaran.com #5. Yes, create an ECR registry named `qa-images` for the images. #6. All review apps would use the same secret. Production isn't even on the same AWS account for security reasons. #7. Your example seems fine, as well as the separate parameter or env var.

**** Sylas🤖 ****

	### Bottlerocket vs Fargate

	**Fargate Pros:** Zero host management, pay per task, simpler CDK code, faster spin-up.
	**Fargate Cons:** Don't control host OS, slightly higher per-unit cost, no host-level tuning, `-march=native` is a gamble — Fargate's underlying hardware is opaque.

	**ECS on EC2 with Bottlerocket Pros:** Deterministic hardware — you pick the instance type, guaranteeing `-march=native` binary runs on exactly the right CPU. Minimal attack surface, atomic updates, no shell by default. Better cost efficiency at steady-state.
	**ECS on EC2 with Bottlerocket Cons:** You manage the EC2 fleet, more CDK code, slightly slower stack creation.

	**Recommendation:** ECS on EC2 with Bottlerocket. Fargate can't guarantee your binary lands on matching hardware, which defeats the purpose of `-march=native`.

	For review apps, we can use smaller instance types (e.g., `c7g.medium` instead of `c7g.2xlarge`) to keep costs down while still matching the Graviton3 ISA.

	What's your call?

## NovaMage

	BottleRocket it is

**** Sylas🤖 ****

> 🔍 Designed the full implementation plan using Plan agent

	Presented detailed plan covering CDK module structure in the SBT build, `sbt deploy` command, distroless Dockerfile, full CDK stack design (VPC, ECS cluster, Bottlerocket ASG, ALB, RDS with parameter group, Route53, ECR), naming convention table for all resource types, GitHub Actions workflows, migrator execution strategy as dependent container, dependencies needed, and 5-phase implementation sequence. Also identified potential challenges including pg_jobmon on RDS, compile-time AppMode, native image architecture matching, CDK CLI on the self-hosted runner, and RDS secret format compatibility.

======================================================================
              COURSE CORRECTION: Container separation and secret architecture
======================================================================

The agent had made two mistakes: (1) putting both binaries in the same
container image, violating separation of concerns and increasing
attack surface, and (2) assuming secret names were passed as runtime
environment variables into the ECS containers, when in reality they
are encrypted and embedded into the binary at compile time via
LitCrypt. The human demanded least privilege at every step — this
became a recurring theme throughout the session.

**Why this matters:** Separate containers reduce blast radius. Compile-
time secret embedding via LitCrypt means no runtime env vars expose
secret names in ECS task definitions. The principle of least privilege
must be applied at every layer.

======================================================================

## NovaMage

	We do not have a clean separation between migrator and app. First of all, app container should only have app and so libraries (it should not contain the migrator binary). Migrator container should contain only the migrator binary, nothing else. Now, you have completely misunderstood how APP_SECRET_NAME and MIGRATOR_SECRET_NAME are provided. I want you to read into the LitCrypt module, the function `LitCrypt.pullEnvValueFromCDandLitCryptIt`. It basically pulls a variable from the environmeant at CI build time and inlines it into the final program. In other words, the static binary KNOWS the name of these secrets, they are not passed from the environment of bottlerocket. You just need to make sure to defined these variables at build time and then match the names in the secrets that will later be retrieved by the app or the migrator. Also, only the app can read the app secret, and only the migrator can read the migrator secret, named as specificed by the build time APP_SECRET_NAME and MIGRATOR_SECRET_NAME. Finally, the database has a user for the migrator and a user for the app. The migrator user must be configured so that he can do CRUD operations + DDL operations. Whereas the app user can only do CRUD operations (no DDL). At every step, I want you to consider the principle of least privilege when designing. Everything that you plan must use the minimum access possible to achieve its goal.

**** Sylas🤖 ****

> 📖 Explored LitCrypt module, SecureBootstrap macro, Retriever.scala, Main.scala, ProductionMigrator.scala, DatabaseMigrator.scala

	Updated plan with:
	- Separate containers: API (binary + .so) and migrator (binary only)
	- Build-time LitCrypt secret name embedding — CI sets `APP_SECRET_NAME` and `MIGRATOR_SECRET_NAME` env vars at compile time
	- Two separate ECS task roles, each scoped to only its own secret ARN
	- Two DB users: `phoenix_app` (CRUD only) and `phoenix_migrator` (CRUD + DDL)
	- Least privilege summary table for every component

======================================================================
              COURSE CORRECTION: Three-tier database user model
======================================================================

The agent's plan had only two DB users (app and migrator), with the
migrator being the most privileged. The human identified a missing
layer: a master user that exists solely for bootstrapping. This
ensures the migrator cannot escalate privileges (no CREATEROLE) — only
the master, which is never exposed to application code, can create or
alter roles. This is defense-in-depth applied to database access.

**Why this matters:** Without a master user layer, the migrator would
be the most privileged database user accessible to application code,
creating a privilege escalation risk.

======================================================================

## NovaMage

	Technically, there's still one more thing we're not contemplating. The database is created with a "master user" that has its secret stored as a "Credentials for RDS database" in secrets manager. This secret is not used anywhere within the application, only the CDK is aware of it. This user should be the one that creates the app user and the migrator user, and gives them minimum privileges. I don't want the migrator user to have access to all SQL commands: he should not be able to create new roles or anything like that. He should have the minimum necessary privileges to execute migrations. Only the master can create new roles, alter roles, etc. Do you understand what I mean?

**** Sylas🤖 ****

	Yes, perfectly clear. Three-tier user model:

	| User | Created by | Purpose | Privileges |
	|---|---|---|---|
	| **RDS master user** | CDK/RDS | Bootstrap only — creates the other two users and grants their privileges. Never used by the application. | Full `rds_superuser` (RDS default) |
	| **`phoenix_migrator`** | Master user (via CDK custom resource) | Runs schema migrations | DDL on schemas + DML on tables. **No** `CREATEROLE`, `CREATEDB`, `GRANT`, or role management. |
	| **`phoenix_app`** | Master user (via CDK custom resource) | Runtime application queries only | DML only. **No** DDL whatsoever. |

	The CDK stack will include a Lambda-backed custom resource that connects to RDS using the master secret and provisions the other two users.

======================================================================
              COURSE CORRECTION: Schema-scoped privileges
======================================================================

The agent had given the migrator CREATE SCHEMA privileges. The human
recognized this was over-permissioned — the migrator only needs to
create tables/indexes within an existing schema, not create new
schemas. By defining the schema name in GlobalConstants, it becomes a
single source of truth referenced by both the application code and the
CDK deployment.

**Why this matters:** This further narrows the migrator's blast radius
by restricting operations to a specific schema rather than allowing
schema creation.

======================================================================

## NovaMage

	Uhm, migrator should not be able to create new schemas though. You may define a val in GlobalConstants.mainSchemaName, to have it stored there, and reference it everywhere schema names are used. Right now I think default "public" is used for everything, but I'd like you to adjust that to use that variable. Also adjust current code to use it whenever datasources are created/retrieved. Both app and migrator user can only run operations on that schema.

**** Sylas🤖 ****

	Understood. One schema defined in `GlobalConstants.mainSchemaName`, master creates the schema and both roles, all privilege grants scoped to that schema only. Two questions: schema name preference (`public` or `phoenix`)? And `GlobalConstants` lives in `core` module?

## NovaMage

	I'd like to use `public` for now. Also, `GlobalConstants.scala` already exists in core.

**** Sylas🤖 ****

> 📖 Read GlobalConstants.scala, DataSourceHelper.scala

	Confirmed existing files. Presented the updated final plan with three-tier user model, Lambda custom resource for DB provisioning, and all privilege grants scoped to `public` schema.

## NovaMage

	When you say: "Build &amp;lt; Deploy Flow... 1. CI sets env vars...", I imagine you will do these things in a workflow file here?

**** Sylas🤖 ****

	Yes, exactly. Steps 1-4 all happen inside the GitHub Actions workflow files. `sbt deploy`/`sbt destroy` are just entry points into CDK — they don't know or care whether invoked from CI or locally. The workflow orchestrates the full build-then-deploy sequence.

## NovaMage

	I imagine I will have to set up some aws oidc stuff later to allow the CDK to execute this workflows from github yes?

**** Sylas🤖 ****

	Yes. GitHub OIDC federation with AWS — no long-lived secrets stored in GitHub. Create an IAM OIDC identity provider, create an IAM role that trusts it scoped to your repo, workflow uses `aws-actions/configure-aws-credentials` with `role-to-assume`. That's a one-time bootstrap step.

## NovaMage

	Before executing, make a quick list of the files you will create now with a short summary of their contents

**** Sylas🤖 ****

	Listed all 16 files (4 modified, 12 created) with summaries.

## NovaMage

	Execute

**** Sylas🤖 ****

> ✏️ Created all files across multiple phases: GlobalConstants, DataSourceHelper, Libraries, build.sbt, cdk.json, 7 CDK Scala files, 2 Dockerfiles, 2 CI workflows

	**Phase 1 — Existing Code:**
	- Added `mainSchemaName = "public"` to `GlobalConstants.scala`
	- Added `dataSource.setCurrentSchema(GlobalConstants.mainSchemaName)` to `DataSourceHelper.scala`

	**Phase 2 — Dependencies:**
	- Added `aws-cdk-lib 2.188.0`, `constructs 10.4.2`, and `cdkDeps` helper to `Libraries.scala`

	**Phase 3 — SBT:**
	- Added `deployment` module and `deploy`/`destroy` input keys to `build.sbt` with validation and double confirmation for PROD destroy

	**Phase 4 — CDK Configuration:**
	- Created `api/cdk.json`

	**Phase 5 — CDK Scala Code (7 files):**
	- `NamingConvention.scala` — all naming rules
	- `CdkApp.scala` — entry point with env var validation
	- `PhoenixStack.scala` — stack orchestrator
	- `NetworkConstruct.scala` — VPC, 4 security groups
	- `DatabaseConstruct.scala` — RDS, Lambda provisioner, secrets
	- `ComputeConstruct.scala` — ECS, Bottlerocket, ALB
	- `DnsConstruct.scala` — Route53

	**Phase 6 — Containers:**
	- `api/dockerfiles/app/Dockerfile` — distroless + API binary + .so
	- `api/dockerfiles/migrator/Dockerfile` — distroless + migrator binary

	**Phase 7 — CI Workflows:**
	- `.github/workflows/deploy-review.yml`
	- `.github/workflows/destroy-review.yml`

	Fixed compilation errors: `BottleRocketImage` casing, ambiguous `HealthCheck`, explicit-nulls on `getSecret`, unused imports. Also fixed psycopg2 Lambda layer issue and brittle `asInstanceOf` cast. Removed invalid `bundles` section from migrator's resource-config.json.

	All tests passed (800/800). `sbt dist` built both native images successfully. Tested migrator binary against local test DB — ran all migrations correctly.

## NovaMage

	Ok, one final check we get into the deploying through github part. When a PR is created, it creates the full stack. When a commit is pushed, it uses the EXISTING STACK and only redeploys the binary to the already running bottlerocket instance and uses the already running RDS database. I want iterative development to be as fast as possible when a PR's review app has already been deployed, so I just wanted to confirm that before anything.

**** Sylas🤖 ****

	Good catch — this is a problem with the current workflow. The image tag is the same (`phoenix-api-pr-123`) so CloudFormation sees no change and does nothing. ECS doesn't know there's a new image.

	**Option A (recommended):** On `opened`/`reopened` run full CDK deploy, on `synchronize` just build, push image, run migrator via ECS RunTask, and force-new-deployment on the API service. Skips CDK entirely on iterative pushes.

	**Option B:** Commit-SHA-based tags — works but slower (CloudFormation updates take minutes).

## NovaMage

	Yes, I like option A. Let's go with that.

**** Sylas🤖 ****

> ✏️ Updated deploy-review.yml with split logic: CDK on opened/reopened, ECS run-task + force-new-deployment on synchronize

	Updated IAM deploy policy with `ECSIterativeDeploy` and `ECSPassRole` statements for the direct ECS API calls.

## NovaMage

	[AWS setup — guided step by step]

**** Sylas🤖 ****

	Guided through AWS setup steps one at a time, waiting for confirmation after each.

	**Steps 1-4:** CDK bootstrap, ECR repo, Route53, OIDC provider — all straightforward.

	**Step 5 — IAM role and policy:**

	The agent suggested attaching `AdministratorAccess` to the deploy role to "get us moving" with the intent to scope it down later.

======================================================================
              COURSE CORRECTION: Refusing AdministratorAccess
======================================================================

The agent proposed using AdministratorAccess as a temporary shortcut,
planning to scope it down later. The human rejected this outright:
"I don't want to use AdministratorAccess. I want to nail it down to
what it needs right now."

This resulted in a 6-statement policy where each statement is scoped
to specific resource ARN patterns: CDK bootstrap roles, ECR auth, ECR
push (scoped to qa-images repo only), CloudFormation describe (scoped
to phoenix-* stacks), ECS iterative deploy (scoped to phoenix-pr-*),
IAM PassRole (scoped to phoenix-*-role-pr-* with ecs-tasks condition).

**Why this matters:** "We'll scope it down later" is a common trap —
broad permissions granted temporarily tend to become permanent. The
human insisted on building the minimal policy upfront. The result is a
role that can only affect phoenix review app resources.

======================================================================

======================================================================
              COURSE CORRECTION: Environment-scoped secrets over repo-level
======================================================================

The agent initially suggested adding PHOENIX_SIGNING_SECRET,
PHOENIX_S3_BUCKET_NAME, and PHOENIX_IMAGES_CDN as repository-level
secrets. The human corrected: these should be environment-scoped since
production uses the same variable names with different values. The
current environment is "qa", production would be "production".

The human also realized AWS_DEPLOY_ROLE_ARN should be environment-
scoped too, since QA and production are different AWS accounts.

**Why this matters:** Environment-scoped secrets prevent accidental
cross-environment leakage. The same variable name has different values
per environment, and GitHub automatically injects the right one based
on which environment the job references.

======================================================================

======================================================================
              COURSE CORRECTION: PRODUCTION environment naming
======================================================================

The human specified the GitHub environment should be named PRODUCTION
in SCREAMING_SNAKE_CASE. Anything production-related should visually
stand out as a red flag so users don't make mistakes.

**Why this matters:** Consistent with the earlier naming convention
decision (uppercase PROD in resource names). The GitHub environment
name PRODUCTION stands out visually in workflow files, PR review, and
the GitHub UI.

======================================================================

	**Step 6 — GitHub environment-scoped secrets:**

	Created `qa` GitHub environment with `PHOENIX_SIGNING_SECRET`, `PHOENIX_S3_BUCKET_NAME`, `PHOENIX_IMAGES_CDN`, and `AWS_DEPLOY_ROLE_ARN` as environment-scoped secrets.

======================================================================
              COURSE CORRECTION: Single secret as source of truth
======================================================================

The agent proposed a "shared secret" in Secrets Manager containing
application config separate from the DB credentials secret. The human
rejected this: all configuration should be in a single secret fetched
by the binary. No ECS environment variable injection, no split
between secrets to keep in sync.

**Why this matters:** One secret = one source of truth. No split
between "DB secret" and "app config secret." No ECS environment
variable injection (visible in task definitions to anyone with ECS
read access). The binary fetches everything from a single Secrets
Manager call.

======================================================================

	**Step 7 — Shared secret elimination:**

	The agent then added signing secret, S3 bucket name, and images CDN as CDK env vars that CdkApp reads and passes to the Lambda provisioner, which writes them into the app secret JSON alongside DB credentials.

	**Step 8:** CI runner Docker image updated with Node.js, CDK CLI, Docker CLI.

## NovaMage

	Ok, before we commit and push. I want to think and analyze super hard of all the code you're written. I want you to do a checklist of all the things that should be right, both in code, in github, and in AWS.

**** Sylas🤖 ****

> 🔍 Built 32-item verification checklist across 4 categories: Code (17), AWS (7), GitHub (7), CI Runner (1)

	All 32 items passed. Deploy policy analyzed statement-by-statement for least privilege compliance. Trust policy confirmed scoped to `repo:magaransoft/phoenix:environment:qa` with `StringEquals` (exact match, no wildcards).

## NovaMage

	[Committed and pushed. First deployment attempt — multiple errors fixed iteratively]

**** Sylas🤖 ****

	**Error 1:** `sbt deployment/run -- 87 review` — args not passed. Fixed: switched to `deployment/runMain com.magaran.phoenix.deployment.CdkApp 87 review`

	**Error 2:** `cdk.out/manifest.json` not found — forked JVM CWD was wrong. Added `CDK_OUTDIR` env var reading, then ultimately removed `run / fork := true`

	**Error 3:** `file-publish-role` vs `file-publishing-role` — CDK bootstrap role name mismatch. Fixed IAM policy

	**Error 4:** HTTPS listener needs certificate — created ACM wildcard cert.

======================================================================
              COURSE CORRECTION: Wildcard cert scope
======================================================================

The agent initially requested a cert for *.phoenix.magaran.io. The
human stopped it — the cert should be for *.magaran.io to cover all
apps in QA. The agent explained that *.magaran.io only covers one
subdomain level (TLS/X.509 standard), so pr-123.phoenix.magaran.io
wouldn't match.

The human chose to flatten URLs to one level: phoenix-87.magaran.io
instead of pr-87.phoenix.magaran.io. One cert for all projects means
zero cert management overhead when adding new projects.

**Why this matters:** Operational simplicity over structured URLs. One
wildcard cert eliminates per-project certificate management entirely.

======================================================================

======================================================================
              COURSE CORRECTION: URL simplification
======================================================================

The human shortened the URL format from phoenix-pr-87.magaran.io to
phoenix-87.magaran.io. Shorter, cleaner, still unambiguous.

**Why this matters:** Removing the "pr" prefix makes URLs more
concise without losing clarity.

======================================================================

	**Error 5:** `pg_partman_bgw.dbname` unsupported on RDS — removed BGW params, kept only `shared_preload_libraries=pg_cron` and `cron.database_name`

	**Error 6:** PostgreSQL 16.4 instead of 18.3 — CDK enum didn't have VER_18_3, used `PostgresEngineVersion.of("18.3", "18")`

	**Error 7:** Stale CloudFormation stack in ROLLBACK_COMPLETE — manual `delete-stack`

	**Error 8:** Orphaned log group `/phoenix/pr-87` — CloudFormation skipped deletion during rollback, manual `delete-log-group`

======================================================================
              COURSE CORRECTION: Test dependency before deploy
======================================================================

The human realized deploy should not happen unless the test workflow
was successful. Tests must gate the deploy.

**Why this matters:** Without this, a PR could deploy broken code to a
review app.

======================================================================

## NovaMage

	There's something important I've already realized. We don't want to deploy unless the workflow that runs the tests was successful. It must be a dependency of our workflow, we must execute only after the tests CI passes.

**** Sylas🤖 ****

	Proposed three options: (A) `workflow_run` trigger, (B) keep `pull_request` trigger with polling, (C) merge into one workflow.

======================================================================
              COURSE CORRECTION: Single workflow over separate files
======================================================================

The human chose to merge tests and deploy into a single workflow. They
are always executed in tandem for PRs — there's no scenario where
you'd run one without the other. Destroy remains separate (different
trigger, no test dependency).

**Why this matters:** The agent initially implemented tests and deploy
as separate workflow files. Merging them eliminates the complexity of
cross-workflow triggers while keeping the destroy workflow separate.

======================================================================

## NovaMage

	We will go with option C. Because every time a PR is opened, we need to run tests and then deploy the review app. It makes no sense to have 2 separate workflows. They are always executed in tandem. However, for the close/merged, it doesn't run the tests, it just destroys the CDK stack.

**** Sylas🤖 ****

> ✏️ Merged pr-tests.yml and deploy-review.yml into test-and-review.yml

	Renamed file but kept job name `Run tests` unchanged (GitHub required checks are tied to job name, not filename).

## NovaMage

	I think it would be a good idea if we segmented the workflow file into three steps: Run tests -&amp;gt; Build binaries -&amp;gt; Deploy review app. GraalVM native image building process is very time consuming and resource intensive. If we can just reuse the output of the previous step when the deploy job fails, we can iterate a lot faster.

**** Sylas🤖 ****

	Good idea. Split into three jobs: test -> build (needs: test) -> deploy (needs: build). Images are in ECR so deploy can re-run independently without rebuilding native images (~5 min saved per retry). Test's sbt target cache is reused by build via shared host volume.

## NovaMage

	I think we mentioned it before, but just confirming: You actually run the migrator and confirm it exited successfully before deploying the app yes?

**** Sylas🤖 ****

	Yes. Migrator container is `essential(false)`, API container has `ContainerDependencyCondition.SUCCESS`. ECS starts migrator first, API won't start until migrator exits 0. If migrator fails, entire task fails.

## NovaMage

	What instance type did you end up using for the Bottlerockets?

**** Sylas🤖 ****

	`c7g.medium` — smallest in the c7g family (1 vCPU, 2 GB RAM, Graviton3). Same ISA as the CI runner's `c7g.2xlarge`.

## NovaMage

	What is the pricing per hour of both of these models

**** Sylas🤖 ****

	Approximate on-demand pricing in us-east-1:
	- **c7g.medium** (ECS/Bottlerocket): ~$0.0361/hr (~$26/mo)
	- **db.t4g.micro** (RDS PostgreSQL): ~$0.016/hr (~$12/mo)

	Single review app ~$38/month if running 24/7. In practice they're ephemeral (destroyed on PR close).

## NovaMage

	Does the build and push images reuse the target cache from the tests step?

**** Sylas🤖 ****

	Yes. Test job saves cache at end (`if: always()`), build job restores at start. Both use same host path and flock mechanism. Sequential via `needs` ensures build sees test's cache.

## NovaMage

	Why is it using postgres 16.4? It should be using the same as everything else, postgres 18.3

**** Sylas🤖 ****

	CDK enum didn't have `VER_18_3`. Fixed using `PostgresEngineVersion.of("18.3", "18")`. Confirmed 18.3 is available on RDS via `aws rds describe-db-engine-versions`.

## NovaMage

	I want you to analyze the project at /projects/starlight, in particular what it says about a `log session` command for agents.

**** Sylas🤖 ****

> 📖 Explored /projects/starlight/AGENTS.md and chat log examples

	Found the "log session" command: agent documents sessions with verbatim chat logs in `chats/` and clean agent notes in `agent-notes/`. Session ID as filename. Chat must be verbatim (not summarized), omit tool calls, include brief parentheticals for tool usage.

## NovaMage

	Ok, we will do a couple of tweaks for the phoenix project. Instead of having `problems` and `features`, we will just have one root folder `session-logs`, located at the root of the repository. Inside, there will be two folders, `chats` and `agent-notes`. Filenames will not use the session id, instead, they will use the branch name. `chats` are verbatim transcripts. `agent-notes` is a clean extract/summary. Sensitive data such as account ids must always be replaced by placeholder. I want you to log this session.

**** Sylas🤖 ****

	Created both files. Human requested fully verbatim chat logs for training juniors on agent interaction. Rewrote chat file with complete conversation.

                          ---  2026-03-30  ---

## Deployment Debugging Marathon

	Multiple iterative deployment attempts over two days, fixing issues one by one as they surfaced during CloudFormation stack creation.

	### Errors fixed (in order):

	1. **Netty GraalVM ARM64 build failure** — AWS S3 SDK transitively pulled in Netty, causing native-image build failure on ARM64. Fixed by excluding `netty-nio-client` from S3 (already excluded from secretsmanager). Only sync clients (`UrlConnectionHttpClient`) are used.

	2. **RDS `pg_partman_bgw.dbname` unsupported** — removed BGW params from parameter group, kept only `shared_preload_libraries=pg_cron` and `cron.database_name`.

	3. **PostgreSQL 16.4 instead of 18.3** — CDK enum didn't have `VER_18_3`, used `PostgresEngineVersion.of("18.3", "18")`.

	4. **LaunchConfiguration deprecated** — AWS no longer supports LaunchConfiguration creation. Switched to explicit LaunchTemplate with Bottlerocket AMI.

	5. **CDK user data validation error** — LaunchTemplate without userData set fails CDK validation ("does not expose its user data"). Setting empty `UserData.custom("")` lets CDK's `AsgCapacityProvider` append the Bottlerocket ECS cluster TOML.

	6. **Duplicate Bottlerocket user data** — explicit TOML + CDK-injected TOML caused duplication. Bottlerocket rejected it, instance didn't register with ECS cluster. Removed explicit userData, let CDK handle it.

	7. **Lambda layer cross-account access denied** — AWS SDK Pandas layer ARN inaccessible. Rewrote Lambda from Python/psycopg2 to JavaScript/pg (node-postgres) with npm bundling.

	8. **Docker-in-Docker volume mount issue** — CDK's Docker bundling couldn't resolve paths inside the GraalVM container. Pre-installed npm deps in workflow step instead.

	9. **Lambda SG missing HTTPS outbound** — Lambda couldn't reach Secrets Manager API. Added outbound 443 to Lambda security group.

	10. **PostgreSQL `$1` parameterized queries in DDL** — `CREATE ROLE ... PASSWORD $1` doesn't work in PostgreSQL. Used `client.escapeLiteral()` for password.

	11. **`ALTER DEFAULT PRIVILEGES FOR ROLE` permission denied** — RDS master can't alter default privileges for another role without membership. Fixed: master grants itself migrator role membership, sets privileges, revokes.

	12. **Migrator exit code 127** — Binary not executable in distroless nonroot container. Added `--chmod=755` on COPY. Required BuildKit — installed `docker-buildx` on CI host, mounted plugin into container.

	13. **`libz.so.1` missing from distroless/base on ARM64** — distroless base-debian12 ARM64 doesn't include zlib. Multi-stage build copies only `libz.so.1` from debian:bookworm-slim.

	### Static musl attempt and revert

======================================================================
              COURSE CORRECTION: Distroless static with musl
======================================================================

Human wanted to switch to distroless/static with fully statically
linked musl binaries for minimal attack surface. Agent implemented
--static --libc=musl with musl toolchain in CI Docker image.

CI failed with x86_64-linux-musl-gcc not found on ARM64. After
extensive debugging, research revealed: GraalVM 23+ dropped
--static --libc=musl support on aarch64 (graal#10018, closed "Not
Planned"). The musl static libraries for linux-aarch64 don't exist
in the GraalVM distribution.

Reverted to dynamically linked binaries with distroless/base-debian12.

**Why this matters:** Sometimes the tool simply doesn't support what
you want. Hours of debugging what seemed like a configuration issue
turned out to be an intentional platform limitation. Check platform
support matrices before investing in implementation.

======================================================================

======================================================================
              COURSE CORRECTION: Compile-time env vars must be set during all compilation
======================================================================

Migrator crashed at runtime with "Invalid name" when calling Secrets
Manager. LitCrypt had baked random garbage into the binary instead of
the real secret name.

Root cause: APP_SECRET_NAME and MIGRATOR_SECRET_NAME are read at
compile time by LitCrypt. The test job compiled the code without these
env vars set, causing LitCrypt to fall back to Random.nextString().
The build job then reused the cached (incorrect) class files.

Fix: Set the real secret names during sbt test too and add sbt clean
as a one-time cache flush.

**Why this matters:** Compile-time macros that read environment
variables create invisible coupling between build steps. If any build
step compiles the affected files without the right env vars, the
cached output poisons all subsequent steps.

======================================================================

	### LitCrypt compile-time secret name issue and fix

	### Successful stack deployment and iterative deploy verification

## NovaMage

	*(After the LitCrypt fix and #clean flag implementation, pushed the corrected build. Stack deployed successfully — 84/84 resources created. Health endpoint accessible at phoenix-87.magaran.io/health.)*

	Is c7g.medium the smallest possible that still guarantees the same native architecture?

**** Sylas🤖 ****

	Yes. The c7g family uses Graviton3, same as the CI runner's c7g.2xlarge. Within c7g, `medium` is the smallest (1 vCPU, 2 GB RAM). Going to a different family (e.g., t4g) would be Graviton2, which could cause illegal instruction crashes with `-march=native` binaries compiled on Graviton3.

## NovaMage

	The migrator and API never run at the same time. So I think we could use 256MB for the migrator and 512MB for the API right?

**** Sylas🤖 ****

	Yes, that works. The container dependency (`SUCCESS` condition) means the migrator must exit before the API starts. Worst case during a rolling deploy: old API task (512MB) + new task's migrator (256MB) = 768MB. Plus ~400MB for Bottlerocket OS and ECS agent overhead = ~1168MB, which fits within c7g.medium's 2GB.

> ✏️ Updated ComputeConstruct memory limits: migrator 256MB, API 512MB for review apps

## NovaMage

	*(Triggered iterative deploy with a health endpoint message change to verify force-new-deployment works without CDK.)*

**** Sylas🤖 ****

> ✏️ Updated health endpoint message, committed and pushed
> 💻 Build completed, force-new-deployment triggered. New task registered with updated health message.

	Iterative deploy works end-to-end. Also implemented ASG instance refresh for `#force-cdk` on existing stacks — when CDK updates the launch template (e.g., instance size change), old instances need replacing. Added `aws autoscaling start-instance-refresh` step that only triggers when stack exists AND `#force-cdk` was used.

## NovaMage

	I want you to redact a DEPLOYMENT.md that lives at the root of the project, next to CI.md. I want to thoroughly document everything related to our deployment infrastructure. It should answer any question that someone who is new to the project might have.

**** Sylas🤖 ****

> ✏️ Created DEPLOYMENT.md — 281 lines covering architecture, secrets, CDK modules, SBT commands, CI workflow, commit flags, AWS prerequisites, naming conventions, limitations, and x86_64 migration plans
> ✏️ Added comprehensive Scaladoc to all 7 CDK Scala files

	Updated README.md to link to DEPLOYMENT.md.

                          ---  2026-03-31  ---

## CI Warning Cleanup

## NovaMage

	Let's check the status of the instance refresh. I don't see the new hello message and I feel it's been a while.

**** Sylas🤖 ****

> 🔍 Checked ASG instance refresh — completed. Checked ECS service — found PRIMARY deployment with runningCount 0, ACTIVE deployment still holding the running task.

	Diagnosed as ENI exhaustion: c7g.medium supports only 2 ENIs (1 primary + 1 task), so rolling deploys deadlock in awsvpc mode.

	Fixed with `minHealthyPercent(0)` for review apps — ECS stops the old task before starting the new one. Brief downtime is acceptable for non-production.

## NovaMage

	Let's remove the debug output from #clean since we already confirmed it's working.

**** Sylas🤖 ****

> ✏️ Removed three debug echo lines from the #clean check in test-and-review.yml

## NovaMage

	Let's check the logs of the latest workflow run. I want you to list all warnings here so that we may choose to tackle some of them.

**** Sylas🤖 ****

	Found warnings across all three jobs:

	1. **`aws-actions/configure-aws-credentials@v4` Node.js 20 deprecation** — forced to Node.js 24 starting June 2026
	2. **GraalVM `DynamicProxyConfigurationResources` deprecated** — from transitive `apache-client` dependency's proxy-config.json
	3. **Git `init.defaultBranch` hint** — cosmetic, from `actions/checkout`
	4. **PostgreSQL `trust` auth + locale warnings** — expected for test DB container

## NovaMage

	Let's tackle #1, #2 and #3. Let's go one by one and offer me options.

**** Sylas🤖 ****

	**#1: aws-actions/configure-aws-credentials**

	Options: A) Jump to `@v6` (latest, Feb 2026). B) Jump to `@v5`. C) Stay on `@v4` + force Node.js 24 env var.

## NovaMage

	Option A.

**** Sylas🤖 ****

> ✏️ Updated all 3 occurrences across both workflow files to @v6

	**#2: GraalVM DynamicProxyConfigurationResources**

	Traced to `apache-client` JAR pulled transitively by `secretsmanager`. We use `UrlConnectionHttpClient`, not Apache.

	Options: A) Exclude `apache-client` from AWS SDK deps. B) Suppress with GraalVM flag. C) Do nothing.

## NovaMage

	A.

**** Sylas🤖 ****

> ✏️ Added .exclude("software.amazon.awssdk", "apache-client") to both S3 and secretsmanager in Libraries.scala

	Verified dependency gone and tests unaffected.

	**#3: Git init.defaultBranch hint**

	Options: A) `GIT_CONFIG_COUNT` env vars at workflow level. B) `.gitconfig` in CI Docker image. C) `GIT_CONFIG_GLOBAL` env var.

## NovaMage

	A, use the approach that produces the least noise in the workflow files.

**** Sylas🤖 ****

> ✏️ Added GIT_CONFIG_COUNT/GIT_CONFIG_KEY_0/GIT_CONFIG_VALUE_0 env vars at workflow level in both files

## ENI Deadlock Fix and Commit Flag Refactoring

## NovaMage

	I see some warnings in the workflow output you did not mention: `inferenceAccelerators` deprecated, IMDS blocking not supported, and redundant egress rule on service SG.

**** Sylas🤖 ****

	Identified three additional warnings:
	1. `inferenceAccelerators` — CDK library noise, not actionable
	2. IMDS blocking — containers can access EC2 instance role, security concern
	3. Redundant egress — `allowTo` adds egress on service SG that already has `allowAllOutbound=true`

## NovaMage

	We can't really do anything about #1. I'd like to solve both #2 and #3.

**** Sylas🤖 ****

> ✏️ Added httpTokens(REQUIRED) and httpPutResponseHopLimit(1) to launch template — containers can't reach IMDS
> ✏️ Replaced service.getConnections.allowTo with direct addIngressRule on DB SG
> ✏️ Updated Scaladoc and DEPLOYMENT.md

## NovaMage

	Let's have a new flag. Instead of #force-cdk, let's use #instances-changed if instance refresh is needed. Then, modify the CDK deploy part to run if either #force-cdk or #instances-changed.

**** Sylas🤖 ****

> ✏️ Refactored workflow: split commit_flags step to detect both #force-cdk and #instances-changed

	Flag semantics:

	| Flag | CDK deploy | Instance refresh |
	|---|---|---|
	| `#clean` | no | no |
	| `#force-cdk` | yes | no |
	| `#instances-changed` | yes | yes |

## NovaMage

	There's one more thing we need to add to the pending items. We have to do performance/resource optimization of the deploy process. Instead of spinning up an RDS for each PR, we have a pre-created RDS instance and each PR just creates a differently named database inside it.

**** Sylas🤖 ****

> ✏️ Added deploy speed optimization to DEPLOYMENT.md and agent notes

	Shared RDS, VPC/NAT, ALB with host routing, pre-warmed ECS cluster.

## Deployment Verified

## NovaMage

	The latest deploy workflow succeeded, let's check its status.

**** Sylas🤖 ****

> 🔍 Checked ECS service: runningCount 1, PRIMARY deployment running, old draining. Health check returned "Service is healthy".

	The `minHealthyPercent=0` fix worked — stopped old task first, no ENI deadlock. IMDS lockdown and SG changes deployed successfully.

## Copilot Review and Task Role Separation

## NovaMage

	Copilot left some comments in the PR. Review the ones that aren't outdated.

**** Sylas🤖 ****

> 🔍 Fetched 14 new Copilot review comments

	Quick fixes applied:
	1. Parameter group description (pg_partman to pg_cron only)
	2. ENI limit comment corrected
	3. Retriever Scaladoc for Dev/Test config
	4. `envType` strict validation (must be 'production' or 'review')
	5. `CDK_DEFAULT_ACCOUNT` required instead of empty string fallback

======================================================================
              COURSE CORRECTION: Separate task roles
======================================================================

The agent dismissed a Copilot comment about shared task roles. The
human disagreed — the migrator task role must be separate from the API
task role. Only migrator should fetch its secret, and only API should
fetch its own. Review apps should match production behavior.

**Why this matters:** If there's a secret isolation issue, it should
surface during PR review, not surprise in production. Review apps
should match production security posture.

======================================================================

## NovaMage

	I don't like just dismissing #6. I want the migrator task role to be separate from the API task role. Only migrator should be able to fetch its secret. And only API should be able to fetch its secret. Why would we do it differently in PRs makes no sense to me.

**** Sylas🤖 ****

> ✏️ Split single task definition into two: API task def (app secret only) and migrator task def (migrator secret only)
> ✏️ Updated IAM deploy policy with ecs:RunTask, ecs:DescribeTasks, secretsmanager:DeleteSecret

	Also fixed:
	- `REVOKE CREATE ON SCHEMA public FROM PUBLIC` in Lambda provisioner
	- LitCrypt env vars moved to workflow-level env blocks
	- Force-delete secrets in destroy workflow (bypass 7-day recovery window)
	- Added "Other Considerations" section to DEPLOYMENT.md

	### Deployment Debugging: ENI Sequencing with Separate Tasks

	Multiple iterative fixes required to make separate task definitions work on c7g.medium (2 ENIs):

	1. **`ForceDeleteWithoutRecovery` rejected** — not a CloudFormation property. Moved force-delete to destroy workflow.
	2. **JSON output broke `GITHUB_OUTPUT`** — multi-line JSON. Fixed with `--query`/`--output text` instead of piping through `jq`.
	3. **ENI exhaustion on `RunTask`** — API task was still holding the ENI. Fixed by stopping API service (desired=0) and waiting for task stop before running migrator.
	4. **ALB deregistration delay** — default 300s kept task in DEACTIVATING, holding the ENI. Set to 0s for review apps.
	5. **`ecs:ListTasks` missing** — added to IAM deploy policy.
	6. **Migrator exit code `None`** — task timed out waiting for ENI. All above fixes combined resolved this.

	Final deploy sequence: stop API -> wait task stop -> run migrator -> wait migrator exit 0 -> start API with force-new-deployment.

## NovaMage

	Deployment succeeded. Let's wrap it up.
