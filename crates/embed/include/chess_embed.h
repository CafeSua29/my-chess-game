// chess-host on a thread of this program: crates/embed/src/lib.rs.
#ifndef CHESS_EMBED_H
#define CHESS_EMBED_H

#include <stdbool.h>
#include <stddef.h>

typedef struct ChessHost ChessHost;

// Gets each line the host says, without its line break, on the thread of the host; and NULL once,
// when the host has stopped. The text is valid during the call only.
typedef void (*ChessHostLine)(void *context, const char *line);

// Starts a host with the arguments of the program `chess-host` (without the name of the program).
ChessHost *chess_host_open(size_t count, const char *const *arguments, ChessHostLine say, void *context);

// Gives the host a line of JSON. False when the host has stopped.
bool chess_host_send(const ChessHost *host, const char *line);

// Ends the host and waits until it has: `say` is not called after this. `host` is invalid then.
void chess_host_close(ChessHost *host);

#endif
