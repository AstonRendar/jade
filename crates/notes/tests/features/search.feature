Feature: Search notes
  Background:
    Given an empty vault
    And the note "jade.md" contains "Notes about JADE\nnothing else"
    And the note "other.md" contains "unrelated"

  Scenario: Search finds titles and lines ignoring case
    When the vault is searched for "jade"
    Then the search hits are:
      | path    | line | text             |
      | jade.md | 0    | jade             |
      | jade.md | 1    | Notes about JADE |

  Scenario: Operators narrow the search to tags, properties and tasks
    Given the note "viajes/Roma.md" contains "---\ntags: [lugar]\nestado: hecho\n---\nCiudad eterna\n- [ ] volver\n"
    And the note "Roma.md" contains "- [ ] volver\n"
    When the vault is searched for "tag:lugar [estado:hecho] task-todo:volver OR path:nada"
    Then the search hits are:
      | path           | line | text |
      | viajes/Roma.md | 0    | Roma |

  Scenario: Blank searches are rejected
    When the vault is searched for "   "
    Then the operation fails because the query is empty

  Scenario: Listing the tags of the vault with the notes that use them
    Given the note "A.md" contains "---\ntags: [saga, Lugar/Torre]\n---\nUna #saga y #idea\n"
    And the note "B.md" contains "#lugar/torre en `#código`\n"
    And the note "C.md" contains "sin etiquetas\n"
    When the tags of the vault are listed
    Then the tags are:
      | name        | count |
      | idea        | 1     |
      | Lugar/Torre | 2     |
      | saga        | 1     |
