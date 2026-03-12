# Run: vhs < demo.tape

# Configure output
Output demo.gif

# Configure appearance
Set FontFamily "MesloLGS Nerd Font"
Set FontSize 14
Set Width 1200
Set Height 800
Set WindowBar Colorful
Set Margin 20
Set MarginFill "#674EFF"
Set BorderRadius 10
Set Theme "tokyonight-storm"

# Run app
Type "sshl"
Sleep 500ms
Enter
Sleep 2s

# Navigate
Down 1
Sleep 500ms
Down 1
Sleep 500ms
Up 1
Sleep 500ms

# Search
Type "i"
Sleep 200ms
Type "api"
Sleep 1000ms
Backspace 3
Sleep 500ms

# Search tag
Type "#db"
Sleep 500ms
Type " inte"
Sleep 500ms

# Escape search
Escape
Sleep 500ms

# Quit
Type "q"
Sleep 500ms