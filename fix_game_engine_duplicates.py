#!/usr/bin/env python3
"""
Fix GameEngineTile duplicates by removing all but the first definition
"""

def fix_duplicates():
    with open('crates/vm-hardware/src/lib.rs', 'r') as f:
        lines = f.readlines()

    # Find all GameEngineTile struct definitions
    game_engine_lines = []
    for i, line in enumerate(lines):
        if 'pub struct GameEngineTile' in line:
            game_engine_lines.append(i)

    print(f"Found GameEngineTile definitions at lines: {game_engine_lines}")

    # Keep only the first definition (index 0)
    first_def = game_engine_lines[0]
    duplicates = game_engine_lines[1:]

    print(f"Keeping definition at line {first_def + 1}")
    print(f"Removing duplicate definitions at lines: {[x + 1 for x in duplicates]}")

    # Find the range for each duplicate definition
    ranges_to_remove = []
    for dup_line in duplicates:
        # Find the end of this duplicate definition (next struct or end of file)
        end_line = dup_line
        brace_count = 0
        in_impl = False

        for i in range(dup_line, len(lines)):
            line = lines[i]
            if 'pub struct' in line and 'GameEngineTile' not in line:
                # Found next struct definition
                end_line = i
                break
            elif 'impl GameEngineTile' in line:
                in_impl = True
            elif in_impl and line.strip() == '}':
                # Found end of impl block
                end_line = i + 1
                break
            elif i == len(lines) - 1:
                # End of file
                end_line = i + 1

        ranges_to_remove.append((dup_line, end_line))

    print(f"Removing ranges: {ranges_to_remove}")

    # Remove duplicates from the end to avoid line number shifting
    ranges_to_remove.reverse()

    for start, end in ranges_to_remove:
        del lines[start:end]

    # Write back the file
    with open('crates/vm-hardware/src/lib.rs', 'w') as f:
        f.writelines(lines)

    print("✅ Successfully removed GameEngineTile duplicates")
    print(f"Remaining GameEngineTile definitions: {len([l for l in lines if 'pub struct GameEngineTile' in l])}")

if __name__ == "__main__":
    fix_duplicates()
