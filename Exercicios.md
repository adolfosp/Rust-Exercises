## Exercícios separados por features do Rust

### Variáveis, mutabilidade e shadowing

1. Crie um programa que declare uma variável imutável, tente alterar seu valor e depois resolva o problema da forma correta.
2. Leia um valor do terminal, converta para número e use shadowing para transformar a string original em inteiro.
3. Crie um programa que use constantes para representar limites mínimo e máximo de idade.

### Tipos primitivos

4. Crie um programa que leia dois números inteiros e exiba soma, subtração, multiplicação e divisão.
5. Crie um programa que receba um caractere e informe se ele é vogal.
6. Leia um número decimal e exiba seu dobro e sua metade.

### Controle de fluxo

7. Leia a idade de uma pessoa e classifique em criança, adolescente, adulto ou idoso.
8. Leia um número e informe se ele é positivo, negativo ou zero.
9. Crie um programa que use `match` para identificar o dia da semana a partir de um número.
10. Implemente uma contagem regressiva usando `while`.
11. Gere a tabuada de um número usando `for`.
12. Use `loop` para pedir um valor até o usuário digitar um número válido.

### Funções

13. Crie uma função que receba dois números e retorne o maior.
14. Crie uma função que calcule o fatorial de um número.
15. Crie uma função que receba uma nota e retorne o conceito correspondente.
16. Crie uma função sem retorno que apenas imprima um menu.

### Tuplas e arrays

17. Crie uma tupla com nome, idade e altura, depois imprima cada valor separadamente.
18. Crie um array com 5 números e exiba todos os elementos.
19. Some todos os valores de um array.
20. Encontre o maior valor dentro de um array fixo.

### Structs

21. Crie uma struct `Pessoa` com nome e idade e instancie dois valores.
22. Crie uma struct `Produto` com nome, preço e estoque.
23. Implemente uma struct `Retangulo` e crie uma função que calcule sua área.
24. Crie uma struct `ContaBancaria` e simule depósito e saque.

### Métodos e `impl`

25. Adicione métodos à struct `Produto` para atualizar preço e reduzir estoque.
26. Implemente um método `area()` para `Retangulo`.
27. Crie um método `pode_comprar()` em uma struct `Conta` que valide saldo.
28. Crie uma função associada `new()` para uma struct `Usuario`.

### Enums

29. Crie um enum `Direcao` com norte, sul, leste e oeste.
30. Crie um enum `StatusPedido` com estados como criado, pago, enviado e entregue.
31. Crie um enum `FormaPagamento` e use `match` para imprimir uma descrição.
32. Modele um enum com variantes que carregam dados, como `Pix(String)` e `Cartao(String)`.

### `Option`

33. Crie uma função que receba um vetor e retorne o primeiro elemento usando `Option`.
34. Crie uma função que busque um usuário por id e retorne `Option<Usuario>`.
35. Faça um programa que leia um valor opcional e trate `Some` e `None` com `match`.

### `Result` e tratamento de erros

36. Crie uma função que divida dois números e retorne erro se o divisor for zero.
37. Faça parsing de uma string para inteiro retornando `Result`.
38. Leia um arquivo `.txt` e trate possíveis erros de leitura.
39. Crie um mini sistema de login que retorne erro caso usuário ou senha estejam inválidos.

### Ownership

40. Crie um exemplo em que uma `String` é movida para outra variável.
41. Crie uma função que receba ownership de uma string e a imprima.
42. Retorne uma `String` a partir de uma função e reutilize o valor no `main`.
43. Faça um exemplo que mostre claramente quando um valor deixa de ser válido após move.

### Borrowing e referências

44. Crie uma função que receba `&String` e apenas imprima seu conteúdo.
45. Crie uma função que receba `&mut String` e acrescente um texto ao final.
46. Faça um exemplo com duas referências imutáveis válidas ao mesmo tempo.
47. Faça um exemplo que gere erro ao misturar referência mutável e imutável, depois corrija.

### Slices

48. Crie uma função que retorne a primeira palavra de uma frase usando slice.
49. Pegue uma substring de uma string usando slicing.
50. Crie um slice de um array e imprima seus elementos.
51. Implemente uma função que receba `&str` em vez de `String`.

### `String` e `&str`

52. Crie um programa que concatene duas strings.
53. Remova espaços extras do início e fim de uma string.
54. Conte quantas palavras existem em uma frase.
55. Verifique se uma string contém determinada palavra.

### Vetores (`Vec`)

56. Crie um vetor vazio e adicione 5 números.
57. Percorra um vetor e imprima todos os elementos.
58. Some todos os valores de um vetor.
59. Remova um elemento de um vetor pelo índice.
60. Crie um vetor de structs e liste seus dados.

### `HashMap`

61. Conte quantas vezes cada letra aparece em uma palavra.
62. Crie um mapa de nome para idade e busque um valor pela chave.
63. Implemente um cadastro simples de produtos usando `HashMap`.
64. Faça um contador de palavras em uma frase.

### Pattern matching

65. Use `match` para tratar diferentes variantes de um enum de pagamento.
66. Faça destructuring de uma tupla com `match`.
67. Faça destructuring de uma struct.
68. Trate `Option` e `Result` usando pattern matching.

### Módulos e organização

69. Separe um projeto em módulos `models`, `services` e `utils`.
70. Crie um módulo para operações matemáticas e outro para entrada de dados.
71. Organize uma struct em um arquivo e seus métodos em outro módulo.
72. Treine `pub`, `mod` e `use` em um projeto com múltiplos arquivos.

### Collections e iteradores

73. Use `.iter()` para percorrer um vetor.
74. Use `.map()` para dobrar todos os números de uma lista.
75. Use `.filter()` para manter apenas números pares.
76. Use `.find()` para localizar o primeiro número maior que 10.
77. Use `.collect()` para transformar um iterador em vetor.
78. Use `.fold()` para somar todos os elementos.

### Closures

79. Crie uma closure que some dois números.
80. Crie uma closure que filtre palavras maiores que 5 caracteres.
81. Passe uma closure para uma função que processa números.
82. Use closure com `sort_by_key`.

### Generics

83. Crie uma função genérica que retorne o maior de dois valores comparáveis.
84. Crie uma struct genérica `Caixa<T>` que armazene um valor.
85. Crie uma função genérica para imprimir qualquer tipo que implemente `Debug`.

### Traits

86. Crie uma trait `Descrevivel` com método `descrever()`.
87. Implemente essa trait para `Produto` e `Pessoa`.
88. Crie uma trait com implementação padrão.
89. Faça uma função que receba qualquer tipo que implemente uma trait.

### Lifetimes

90. Crie uma função que receba duas `&str` e retorne a maior.
91. Faça um exemplo simples que precise de anotação explícita de lifetime.
92. Crie uma struct que armazene uma referência e exija lifetime.

### Testes

93. Escreva testes unitários para uma função de soma.
94. Escreva testes para uma função que calcula fatorial.
95. Teste uma função que retorna `Result`.
96. Crie testes de integração para um módulo separado.

### Smart pointers

97. Crie uma lista encadeada simples com `Box`.
98. Crie um valor compartilhado com `Rc`.
99. Crie um contador compartilhado com `Rc<RefCell<i32>>`.
100. Faça um exemplo de árvore usando `Box` e enums.

### Concorrência

101. Crie duas threads que imprimam mensagens diferentes.
102. Divida um vetor em partes e some em paralelo.
103. Crie comunicação entre threads com canal.
104. Faça um contador compartilhado com `Arc<Mutex<i32>>`.

### Macros

105. Crie uma macro simples que imprima uma mensagem personalizada.
106. Crie uma macro que receba vários números e retorne a soma.
107. Crie uma macro inspirada em `vec!`.

### Arquivos e I/O

108. Leia um arquivo e exiba seu conteúdo.
109. Crie um arquivo e escreva texto nele.
110. Leia várias linhas de um arquivo e conte quantas existem.
111. Faça um programa que copie o conteúdo de um arquivo para outro.

### Cargo e crates

112. Crie um projeto com biblioteca e binário.
113. Adicione uma crate externa e use em um exercício simples.
114. Crie um comando customizado no projeto com múltiplos bins.
115. Gere documentação com `cargo doc`.

### Erros customizados

116. Crie um enum de erros para um sistema bancário.
117. Faça uma função que use `Result<T, MeuErro>`.
118. Crie erros distintos para validação, leitura e regra de negócio.

### Projeto integrador

119. Crie uma CLI de tarefas usando structs, enums, vetores, arquivos e tratamento de erro.
120. Crie um mini sistema de estoque com módulos, traits, testes e persistência em arquivo.

Posso, na próxima resposta, transformar isso em uma lista no formato:

* **feature**
* **conceito coberto**
* **3 a 5 exercícios por feature**
* **ordem ideal para estudar**
