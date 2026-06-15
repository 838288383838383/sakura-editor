# Sakura Editor CLI - Terminal code editor
# Built with Nim for blazing fast performance

import std/[os, strutils, terminal, strformat]

const VERSION = "0.1.0"
const EDITOR_NAME = "Sakura Editor CLI"

type
  Buffer = object
    lines: seq[string]
    filename: string
    modified: bool
    cursorX: int
    cursorY: int
    scrollY: int

var
  buffer: Buffer
  running = true
  commandMode = false
  commandBuffer = ""

proc newBuffer(filename: string = ""): Buffer =
  result = Buffer(
    lines: @[""],
    filename: filename,
    modified: false,
    cursorX: 0,
    cursorY: 0,
    scrollY: 0
  )

proc loadFile(b: var Buffer, filename: string) =
  if fileExists(filename):
    b.lines = readFile(filename).splitLines()
    b.filename = filename
    b.modified = false
  else:
    b.lines = @[""]
    b.filename = filename

proc saveFile(b: var Buffer) =
  if b.filename != "":
    writeFile(b.filename, b.lines.join("\n"))
    b.modified = false

proc render(b: Buffer) =
  stdout.eraseScreen()
  stdout.setCursorPos(0, 0)
  
  let width = terminalWidth()
  let height = terminalHeight() - 2
  
  # Status bar
  let statusLeft = fmt" {EDITOR_NAME} v{VERSION}"
  let statusRight = if b.filename != "":
    fmt" {b.filename} " & (if b.modified: "[+]" else: "[-]")
  else:
    " [No Name] "
  
  let padding = width - statusLeft.len - statusRight.len
  let statusBar = statusLeft & ' '.repeat(max(0, padding)) & statusRight
  
  stdout.setStyle({styleReverse})
  stdout.write(statusBar)
  stdout.setStyle({})
  
  # Line numbers
  for i in 0..<min(height, b.lines.len - b.scrollY):
    let lineNum = i + b.scrollY + 1
    let lineContent = b.lines[i + b.scrollY]
    let numStr = fmt"{lineNum:4d} | "
    stdout.setCursorPos(0, i + 1)
    stdout.write(numStr)
    stdout.write(lineContent)
  
  # Command bar
  stdout.setCursorPos(0, height + 1)
  if commandMode:
    stdout.write(fmt":{commandBuffer}")
  else:
    stdout.write(fmt"NORMAL | {b.cursorY + 1}:{b.cursorX + 1} | {b.lines.len} lines")
  
  stdout.flushFile()

proc handleInput(b: var Buffer) =
  let key = getch()
  
  if commandMode:
    case key
    of '\r': # Enter
      let parts = commandBuffer.split(' ')
      case parts[0]
      of "q", "quit":
        if not b.modified:
          running = false
      of "w", "write":
        if parts.len > 1:
          b.filename = parts[1]
        b.saveFile()
      of "wq":
        b.saveFile()
        running = false
      of "q!":
        running = false
      of "e", "edit":
        if parts.len > 1:
          b.loadFile(parts[1])
      else:
        discard
      commandMode = false
      commandBuffer = ""
    of '\x1b': # Escape
      commandMode = false
      commandBuffer = ""
    of '\x7f': # Backspace
      if commandBuffer.len > 0:
        commandBuffer = commandBuffer[0..^2]
    else:
      commandBuffer.add(key)
  else:
    case key
    of ':': # Command mode
      commandMode = true
      commandBuffer = ""
    of 'j': # Down
      if b.cursorY < b.lines.len - 1:
        b.cursorY += 1
        b.cursorX = min(b.cursorX, b.lines[b.cursorY].len)
    of 'k': # Up
      if b.cursorY > 0:
        b.cursorY -= 1
        b.cursorX = min(b.cursorX, b.lines[b.cursorY].len)
    of 'h': # Left
      if b.cursorX > 0:
        b.cursorX -= 1
    of 'l': # Right
      if b.cursorX < b.lines[b.cursorY].len:
        b.cursorX += 1
    of 'x': # Delete char
      if b.lines[b.cursorY].len > 0 and b.cursorX < b.lines[b.cursorY].len:
        b.lines[b.cursorY] = b.lines[b.cursorY].substr(0, b.cursorX - 1) & b.lines[b.cursorY].substr(b.cursorX + 1)
        b.modified = true
    of 'o': # Open line below
      b.lines.insert("", b.cursorY + 1)
      b.cursorY += 1
      b.cursorX = 0
      b.modified = true
    of 'O': # Open line above
      b.lines.insert("", b.cursorY)
      b.cursorX = 0
      b.modified = true
    of 'd': # Delete line
      if b.lines.len > 1:
        b.lines.delete(b.cursorY)
        b.cursorY = min(b.cursorY, b.lines.len - 1)
        b.modified = true
    of 'w': # Save
      b.saveFile()
    of 'q': # Quit
      if not b.modified:
        running = false
    of 'Q': # Force quit
      running = false
    of '\x1b': # Escape sequences
      let next = getch()
      if next == '[':
        let code = getch()
        case code
        of 'A': # Up arrow
          if b.cursorY > 0:
            b.cursorY -= 1
        of 'B': # Down arrow
          if b.cursorY < b.lines.len - 1:
            b.cursorY += 1
        of 'C': # Right arrow
          if b.cursorX < b.lines[b.cursorY].len:
            b.cursorX += 1
        of 'D': # Left arrow
          if b.cursorX > 0:
            b.cursorX -= 1
        else:
          discard
    of '\r': # Enter
      let line = b.lines[b.cursorY]
      let before = line[0..<b.cursorX]
      let after = line[b.cursorX..^1]
      b.lines[b.cursorY] = before
      b.lines.insert(after, b.cursorY + 1)
      b.cursorY += 1
      b.cursorX = 0
      b.modified = true
    of '\t': # Tab
      b.lines[b.cursorY].insert("    ", b.cursorX)
      b.cursorX += 4
      b.modified = true
    of '\x7f', '\b': # Backspace
      if b.cursorX > 0:
        b.lines[b.cursorY] = b.lines[b.cursorY].substr(0, b.cursorX - 2) & b.lines[b.cursorY].substr(b.cursorX)
        b.cursorX -= 1
        b.modified = true
      elif b.cursorY > 0:
        let prevLine = b.lines[b.cursorY - 1]
        let currentLine = b.lines[b.cursorY]
        b.lines[b.cursorY - 1] = prevLine & currentLine
        b.lines.delete(b.cursorY)
        b.cursorY -= 1
        b.cursorX = prevLine.len
        b.modified = true
    else:
      if key >= ' ' and key <= '~':
        b.lines[b.cursorY].insert($key, b.cursorX)
        b.cursorX += 1
        b.modified = true

proc main() =
  var filename = ""
  for i in 1..paramCount():
    let param = paramStr(i)
    if not param.startsWith('-'):
      filename = param
  
  buffer = newBuffer(filename)
  if filename != "" and fileExists(filename):
    buffer.loadFile(filename)
  
  while running:
    buffer.render()
    buffer.handleInput()

  stdout.eraseScreen()
  stdout.setCursorPos(0, 0)

main()
