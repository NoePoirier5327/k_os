; Programme de test du fonctionnement de kos, implémentation du tri par insertion d'un
; tableau d'entier non signés sur 8 bit.
; Par Noé Poirier
; Le 15/12/2026

%define N 10

section .data
  title_msg: db "Insert sort algorithm.", 10
  title_msg_len: equ $-title_msg

  out_of_range_msg: db "Error: the partial insert sort limit should be inside the array, i = "
  out_of_range_msg_len: equ $-out_of_range_msg

section .bss
  array: resb N                 ; Tableau de N entiers non signés sur 8 bits.
  msg: resb 2                   ; Message à afficher sur la console dans disp_array.

section .text
  global _start

_start:
  mov rax, 0x00                 ; On affiche le titre de l'application.
  mov rdi, title_msg
  mov rsi, title_msg_len
  syscall

  lea rax, [rel array]          ; On initialise array.
  push N
  push rax
  call init_array

  mov rbx, 0                    ; i = 0
.for:
  cmp rbx, N                    ; Si i >= N alors fin de boucle.
  jae .end

  push rbx                      ; On trie array entre 0 et i inclus.
  push N
  push rax
  call partial_insert_sort
  
  push N                        ; On affiche array à l'état i + 1
  push rax
  call disp_array

  inc rbx                       ; i ++
  jmp .for                      ; On boucle

.end:                           ; Fin du programme.
  jmp .end


; Initialise le tableau en paramètre de manière décroissante avec en index
; 0 sa taille et à l'index N, la valeur 1. array[i] = n - i - 1
; A appeler via call, tous les registres utilisés par la fonction sont restitués
; après utilisation.
;
; Paramètres
;   * `array` : RSP + 32, adresse du tableau à initialiser.
;   * `len`   : RSP + 40, taille du tableau à initiliaser.
;
; Registres utilisés: RAX, RCX, RSI
init_array:
  push rax                    ; On sauvegarde les registres utilisés.
  push rcx
  push rsi

  mov rsi, [rsp + 32]         ; On récupère l'adresse du tableau.
  xor rcx, rcx                ; i = 0

.loop:
  mov rax, [rsp + 40]         ; rax = len
  sub rax, rcx                ; rax = len - i
  dec rax                     ; rax = len - i - 1

  mov byte [rsi + rcx], al    ; array[i] = k

  inc rcx                     ; ++i

  mov rax, [rsp + 40]
  cmp rcx, rax                ; Si i < N alors on continue.
  jb .loop

.end:
  pop rsi                     ; On restitue les registres utilisés.
  pop rcx
  pop rax

  ret 16                      ; On retourne à l'appelant.


; Affiche le tableau en paramètre sur la console courante.
; A appeler via call, tous les registres utilisés par la fonction sont restitués
; après utilisation.
;
; Paramètres
;   * `array` : RSP + 40, adresse du tableau à afficher.
;   * `len`   : RSP + 48, taille du tableau à afficher.
; 
; Registres utilisés: RAX, RDI, RSI, RBX
disp_array:
  push rax                    ; On sauvegarde les registres.
  push rdi
  push rsi
  push rbx

  mov byte [msg], '['         ; On commence par afficher le début '[ '
  mov byte [msg + 1], ' '

  mov rax, 0x00
  mov rdi, msg
  mov rsi, 2
  syscall

  xor rbx, rbx                ; i = 0

.loop:                        ; Ensuite, on affiche le contenu de array.
  mov rsi, [rsp + 48]         ; On récupère la taille du tableau
  cmp rbx, rsi                ; Si i >= N alors on arrête de boucler.
  jae .loop_end

  mov rsi, [rsp + 40]         ; On récupère l'adresse vers array.
  mov al, [rsi + rbx]         ; On récupère l'élément dans array[i].
  add al, '0'                 ; On le transforme en caractère imprimable.

  mov [msg], al               ; Puis, on l'envoie dans le message affichable.
  mov byte [msg + 1], ' '     ; Et on veut afficher le caractère ' ' à la suite.

  mov rax, 0x00                  ; On affiche msg sur la console.
  mov rdi, msg
  mov rsi, 2
  syscall

  inc rbx                     ; ++i

  jmp .loop                   ; On boucle.

.loop_end:
  mov byte [msg], ']'         ; On affiche la fin du tableau ']\n'.
  mov byte [msg + 1], 10

  mov rax, 0x00
  mov rdi, msg
  mov rsi, 2
  syscall

.end:
  pop rbx                     ; On restitue les registres utilisés.
  pop rsi
  pop rdi
  pop rax

  ret 16                      ; On retourne à l'appelant.


; Trie le tableau array en paramètre entre 0 et i inclus.
; Lève une erreur si i >= len.
; A appeler via call, restitue les registres utilisés.
;
; Paramètres
;   * `array` : RSP + 48, tableau à trier entre 0 et i.
;   * `len`   : RSP + 56, taille totale du tableau à trier.
;   * `i`     : RSP + 64, index compris entre 0 et len exclus définissant l'intervalle dans lequel trier array.
;
; Registres utilisés: RAX, RBX, RCX, RDX, RSI
partial_insert_sort:
  push rax                    ; On sauvegarde les registres utilisés par la fonction.
  push rbx
  push rcx
  push rdx
  push rsi

  mov rcx, [rsp + 48]         ; On récupère array
  mov rbx, [rsp + 56]         ; On récupère len
  mov rax, [rsp + 64]         ; On récupère i

  cmp rax, rbx                ; Si i >= len alors on lève une erreur.
  jb .endif_error

  push rax
  call disp_out_of_range_error

.endif_error:

.for:
  cmp rax, 1                  ; si k < 1 alors on arrête de boucler.
  jb .end

  mov rbx, rax                ; q = k - 1
  dec rbx

  movzx edx, byte [rcx + rax] ; temp1 = array[k]
  movzx esi, byte [rcx + rbx] ; temp2 = array[k-1]

  cmp edx, esi                ; Si array[k] < array[k-1] alors on échange leurs éléments.
  jae .end_swap

  mov byte [rcx + rax], sil   ; array[k]   = temp2
  mov byte [rcx + rbx], dl    ; array[k-1] = temp1

.end_swap:
  dec rax                     ; k --
  jmp .for                    ; On boucle

.end:
  pop rsi                     ; On restitue les registres utilisés.
  pop rdx
  pop rcx
  pop rbx
  pop rax

  ret 24                      ; On retourne à l'appelant.


; Affiche un message de out of range sur la console avec l'index limite fautif.
; A appeler via call, ne restitue pas les registres utilisés les registres utilisés,
; retourne directement à _start.end
;
; Paramètre
;   * `i` : RSP + 8, index limite fautif pour l'erreur.
;
; Registres utilisés: RAX, RDI, RSI
disp_out_of_range_error:
  mov rax, 0x00               ; On affiche le message de out of range.
  mov rdi, out_of_range_msg
  mov rsi, out_of_range_msg_len
  syscall

  mov rax, [rsp + 8]         ; On récupère le caractère de l'index i.
  add rax, '0'

  mov byte [msg], al          ; On envoie l'index vers la chaine affichable.
  mov byte [msg + 1], 10      ; On met le caractère de retour à la ligne.

  mov rax, 0x00               ; On affiche la fin du message d'erreur avec l'index fautif.
  mov rdi, msg
  mov rsi, 2
  syscall

  jmp _start.end              ; On termine le programme.
