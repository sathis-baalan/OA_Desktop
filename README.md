# OA_Desktop — Open Accounts

**A Maxatom Systems Product**

Open Accounts (OA) is a modular desktop accounting application developed using Rust and Slint.

The project aims to provide a reliable, extensible accounting platform for businesses, with a focus on local data ownership, modular architecture and cross-platform support.

## Project Information

| Property | Details |
|---|---|
| Product | Open Accounts |
| Project | OA_Desktop |
| Internal name | OA_Rust |
| Developer | Maxatom Systems |
| Version | V.010 Beta |
| Status | Active Development |

## Technology Stack

- **Programming Language:** Rust
- **Desktop UI:** Slint
- **Database:** SQLite
- **Development Environment:** Visual Studio Code
- **Target Platforms:** Linux and Windows

## Project Architecture

The application follows a modular Rust workspace architecture.

### Core Components

- `oa_core` — Core application services, session management and application coordination.
- `oa_database` — SQLite database management, schema, migrations and data integrity.
- `oa_accounting` — Accounting operations and business logic.
- `ui` — Slint-based desktop user interface.

## Development Principles

- One shared codebase for Linux and Windows.
- Modular and maintainable architecture.
- Separation of UI, business logic and database responsibilities.
- Local-first database operation.
- Incremental development and testing.
- Development database maintained with the source repository.

## Development Roadmap

1. OS and installation checks.
2. User registration.
3. Authentication and session management.
4. Main Dashboard.
5. Accounting masters.
6. Accounting transactions.
7. Financial reports.
8. Testing and Beta release.

## Database Strategy

SQLite is used for local application data.

Development and production databases are maintained separately:

- Development database: tracked in the development repository for testing.
- Production database: independently initialized and maintained on the deployment server.

Database migrations and schema changes are maintained with the source code.

## User Interface

The desktop interface uses a classic Windows XP-inspired visual theme with a light grey interface and blue title bar.

The UI is developed using Slint components.

## Repository

GitHub: https://github.com/sathis-baalan/OA_Desktop

## Organization

**Maxatom Systems**

Developed as part of the Maxatom software platform.

## License

Proprietary project. Licensing and distribution terms will be defined by Maxatom Systems.# OA_Desktop
