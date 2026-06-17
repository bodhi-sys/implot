# Software Requirements Specification (SRS)
## implot: Modern TUI Wrapper for Gnuplot

### 1. Executive Summary
implot is a modern terminal user interface (TUI) wrapper for Gnuplot, written in Rust. It provides an intuitive, feature-rich environment for interactive data visualization with sensible defaults, fuzzy command completion, and a library of customizable templates. The interface follows readline conventions for familiar, efficient command-line interaction.

### 2. Project Overview
**Name:** implot  
**Language:** Rust  
**Primary Goal:** Simplify and enhance Gnuplot usage through a modern, user-friendly readline-like interface  
**Target Users:** Data scientists, engineers, system administrators, and developers who work with data visualization in terminal environments

### 3. Core Features

#### 3.1 Readline-Like Interface
- Traditional readline/REPL command-line interface for Gnuplot interaction
- Single-line command input with familiar readline keybindings
- Multiline support for complex scripts (e.g., shell escape sequences)
- Full command history with up/down arrow navigation
- Reverse history search with Ctrl+R
- History persistence across sessions
- Word-based navigation (Ctrl+Left/Right)
- Line editing: Ctrl+A (home), Ctrl+E (end), Ctrl+K (kill to end)
- Emacs-style and vi-mode keybindings support
- Optional standalone live preview window for plot visualization

#### 3.2 Fuzzy Completion System
- Context-aware fuzzy search for Gnuplot commands and functions
- Trigger fuzzy completion with:
  - Tab key for standard completion
  - Custom keybinding (e.g., Ctrl+F) for fuzzy search mode
- Search results ranked by relevance and frequency
- Real-time filtering as user types
- Quick help/documentation preview for each completion suggestion
- Command history integration with fuzzy search
- Intelligent parameter suggestions based on command context

#### 3.3 Sensible Defaults
- Pre-configured Gnuplot settings optimized for modern terminals
- Default color schemes suitable for light and dark terminal backgrounds
- Automatic terminal type detection and configuration
- Smart axis scaling and label formatting
- Grid and border styles enabled by default for readability
- Reasonable sampling rates for function plots
- Common output format presets (PNG, SVG, PDF, ASCII art)

#### 3.4 Templates Library
- Curated collection of plot templates for common use cases:
  - Line plots (single and multi-series)
  - Scatter plots with regression lines
  - Histograms and bar charts
  - 3D surface plots
  - Heatmaps
  - Time-series visualizations
  - Statistical plots (box plots, violin plots)
  - Multi-plot layouts
- Template browser with search and preview functionality (`:template` command)
- Easy template instantiation with parameter customization
- Custom template creation and storage
- Template versioning and sharing capability

#### 3.5 Gnuplot Integration
- Seamless communication with Gnuplot backend
- Support for both interactive and batch modes
- Script management and execution
- Error handling with informative error messages
- Support for multiple Gnuplot versions
- Live variable and function definition
- Data input via files or clipboard

### 4. Functional Requirements

#### 4.1 Command Line Interface
- `implot` - Launch interactive readline-like REPL
- `implot <file>` - Execute and load Gnuplot script, then enter REPL
- `implot --template <name>` - Start with template and enter REPL
- `implot --preview` - Launch with preview window enabled
- `implot --help` - Display help information
- `implot --version` - Show version information

#### 4.2 REPL Features
- Single-line command input with readline editing
- Automatic command execution on Enter
- Command history with persistence (stored in ~/.implot_history or config dir)
- Reverse history search (Ctrl+R)
- Up/down arrow navigation through history
- Tab completion with fuzzy matching
- Quick feedback/status messages after command execution
- Error reporting with line/context information
- Special commands prefixed with `:` for meta-operations:
  - `:help` - Show command help
  - `:template <name>` - Load template
  - `:export <format> <filename>` - Export plot
  - `:clear` - Clear screen
  - `:history` - Show command history
  - `:preview` - Toggle preview window
  - `:quit` / `:exit` - Exit implot
  - `:load <file>` - Load script
  - `:save <file>` - Save current commands to file

#### 4.3 Execution & Visualization
- Execute commands immediately on Enter
- Optional live preview window showing plot output (`:preview` or Ctrl+P)
- Error messages with helpful context
- Ability to modify and re-run commands via history
- Plot history navigation
- Export plots in multiple formats via `:export` command

#### 4.4 File Management
- Load/save Gnuplot scripts via `:load` and `:save` commands
- Auto-save functionality with configurable intervals
- Session recovery
- Recent files accessible via completion
- Backup creation before overwriting files

#### 4.5 Configuration
- User configuration file (TOML/YAML format) in ~/.config/implot/
- Customizable keybindings (readline-style)
- Theme customization
- Default template paths
- Gnuplot binary path configuration
- Auto-save preferences
- Preview window default settings
- History size and persistence settings
- Editing mode preference (Emacs/Vi)

### 5. Non-Functional Requirements

#### 5.1 Performance
- Sub-second response to user input
- Plot preview updates within 500ms for typical operations
- Fuzzy search completion within 100ms
- Efficient memory usage for large scripts and datasets
- Support for data files up to several GB (via Gnuplot streaming)

#### 5.2 Compatibility
- Cross-platform support: Linux, macOS, Windows
- Terminal compatibility: Works with common terminal emulators
- Gnuplot version support: 4.6+
- UTF-8 support for international characters
- Compatible with standard readline/bash key habits

#### 5.3 Usability
- Minimal learning curve for users familiar with bash/readline
- Comprehensive built-in help system (`:help` command)
- Keyboard shortcuts accessible via `:help`
- Responsive feedback for all user actions
- Clear visual distinction between input, output, and errors

#### 5.4 Reliability
- Graceful error handling
- No data loss on crashes (auto-recovery via history)
- Stable operation under long sessions
- Comprehensive logging for debugging

### 6. User Interface

#### 6.1 Main REPL Interface
```
$ implot
implot> plot sin(x)
<plot renders or preview window opens>

implot> set title "My Plot"
implot> set xlabel "X axis"
implot> set ylabel "Y axis"
implot> replot
<updated plot>

implot> :export png my_plot.png
Exported to my_plot.png

implot> :template line
Available templates: line_basic, line_multi, line_scatter, ...

implot> :quit
$
```

#### 6.2 Live Preview Window (Optional)
- Standalone window displaying Gnuplot output
- Can be toggled with `:preview` command or Ctrl+P keybinding
- Renders plot in real-time or on-demand
- Resizable and movable independent of main REPL
- Separate process or overlay rendering

#### 6.3 Tab Completion Popup
- Inline completion suggestions as user types
- Fuzzy-matched results
- Navigate with Tab/Shift+Tab to cycle through suggestions
- Accept with Tab or arrow keys
- Dismiss with Escape

#### 6.4 Reverse Search (Ctrl+R)
- Interactive history search
- Show matching command with Ctrl+R
- Cycle through matches with Ctrl+R
- Accept with Enter
- Cancel with Escape

### 7. Data Flow

1. User launches implot and enters REPL
2. User types Gnuplot command
3. Tab completion suggests matches (optional)
4. User executes command (Enter)
5. implot sends command to Gnuplot backend
6. Gnuplot processes command and generates output
7. Output displayed in REPL or preview window
8. Command added to history
9. User can re-execute or modify via history/editing

### 8. Technical Architecture

#### 8.1 Core Components
- **REPL Engine:** Readline-like interface (using `rustyline` or similar)
- **Command Parser:** Parse special commands and Gnuplot syntax
- **Completion Engine:** Fuzzy search and ranking for commands/functions
- **Gnuplot Interface:** Process management and IPC
- **Template System:** Template loading, caching, and rendering
- **Configuration Manager:** Settings and preferences handling
- **Preview Renderer:** Optional plot display and formatting
- **History Manager:** Command history persistence

#### 8.2 Dependencies
- `rustyline` for readline-like interface
- `fuzzy-matcher` for fuzzy search
- `serde` for serialization
- `toml` or `yaml` for configuration
- `regex` for syntax parsing
- Optional: `ratatui` for preview window rendering

### 9. Acceptance Criteria

- [ ] REPL launches with readline-like interface on Linux, macOS, Windows
- [ ] Command history persists across sessions
- [ ] Fuzzy completion works with <100ms latency
- [ ] 20+ templates available covering common plot types
- [ ] Special commands (`:help`, `:template`, `:export`, etc.) work correctly
- [ ] Optional preview window displays plots correctly
- [ ] Familiar readline keybindings work (Ctrl+A, Ctrl+E, Ctrl+R, etc.)
- [ ] Configuration file support with customizable keybindings
- [ ] Export functionality supports PNG, SVG, PDF, ASCII
- [ ] Error messages are helpful and actionable
- [ ] Documentation and help system complete via `:help`
- [ ] No crashes during normal operation

### 10. Future Enhancements

- Integration with data processing libraries (polars, pandas via scripts)
- Custom theme creation and sharing
- Plugin system for user-defined templates
- Network plotting for remote data sources
- Integration with version control systems
- Community template repository
- Jupyter notebook integration
- Advanced editing mode with syntax checking

### 11. Documentation Requirements

- User manual with tutorial
- API documentation for contributors
- Template creation guide
- Configuration reference
- Special commands reference
- Troubleshooting guide
- Readline keybindings reference card
- Interactive `:help` system

---

**Status:** Draft  
**Last Updated:** 2026-06-17  
**Version:** 1.0
